//! Shared by the tests: a real service over a store in memory, one `invoke`, one page.
#![allow(dead_code)]

use std::sync::Arc;

use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_rights::OwnerOnly;
use fs_kernel_types::PersonRef;
use fs_objects::testing::{options, owner};
use fs_objects::{By, TursoStore};
use fs_picture_module::{FakeFiles, PictureKinds, StatByRef};
use fs_picture_service::{Limits, PictureCore, PictureService};
use fs_picture_store::ObjectPictures;
use fs_rpc::{ActorOfConnection, FixedPerson, Ports};
use tokio::sync::oneshot;

/// The owner of the tests.
pub fn me() -> PersonRef {
    owner()
}

/// A second person: not the owner of the module.
pub fn other() -> PersonRef {
    use fs_kernel_types::{BasicValue as _, PersonArt, Reference};
    PersonRef {
        id: Reference::parse("urn:uuid:01900000-0000-7000-8000-00000000000b").unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

/// Pictures over a volatile object store, and the seam to the files of the owner (a fake the tests can put a file into, or any
/// other seam).
pub async fn pictures(files: Arc<dyn StatByRef>) -> ObjectPictures<TursoStore> {
    let store = TursoStore::open_with(":memory:", options()).await.unwrap();
    ObjectPictures::new(
        Arc::new(store),
        By::new("urn:fs:test", me()),
        PictureKinds::standard(),
        files,
    )
}

/// Serve the module for `owner` on `picture.sock` in `dir`; `actor` says person or bot. The rules are those of `me()`.
pub async fn serve(
    dir: &std::path::Path,
    owner: PersonRef,
    actor: impl ActorOfConnection + 'static,
) -> (std::path::PathBuf, oneshot::Sender<()>) {
    serve_files(dir, owner, actor, Arc::new(FakeFiles::default())).await
}

/// The same with the files of the owner given (so a test can store a file first).
pub async fn serve_files(
    dir: &std::path::Path,
    owner: PersonRef,
    actor: impl ActorOfConnection + 'static,
    files: Arc<FakeFiles>,
) -> (std::path::PathBuf, oneshot::Sender<()>) {
    serve_seam(dir, owner, actor, files).await
}

/// The same over any seam to the files (one that fails, cannot be reached or does not answer in time).
pub async fn serve_seam(
    dir: &std::path::Path,
    owner: PersonRef,
    actor: impl ActorOfConnection + 'static,
    files: Arc<dyn StatByRef>,
) -> (std::path::PathBuf, oneshot::Sender<()>) {
    let core = PictureCore::new(
        pictures(files).await,
        PictureKinds::standard(),
        Limits::standard(),
        Box::new(OwnerOnly::new(me())),
    );
    let service = PictureService::guarding(core, Ports::new(actor, FixedPerson(owner)), |_| {});
    let socket = dir.join("picture.sock");
    let bound = fs_rpc::bind_socket(&socket).await.unwrap();
    let (stop, stopped) = oneshot::channel::<()>();
    tokio::task::spawn_local(async move {
        let _ = fs_rpc::serve_callers(bound, service, async {
            let _ = stopped.await;
        })
        .await;
    });
    (socket, stop)
}

/// Serve the module of `me()` to a connection whose caller is the person `caller` (not the owner): the rules must refuse it.
pub async fn serve_as_stranger(
    dir: &std::path::Path,
    caller: PersonRef,
) -> (std::path::PathBuf, oneshot::Sender<()>) {
    serve(dir, caller, fs_rpc::OsUserIsPerson).await
}

/// The answer of one `invoke`.
#[derive(Debug, PartialEq, Eq)]
pub struct Answer {
    pub failed: bool,
    pub kind: String,
    pub detail: String,
    pub record: String,
    pub text: String,
}

/// One call; `expect` is the revision the caller saw (empty = none).
pub async fn invoke(
    source: &form_source::Client,
    command: &str,
    record: &str,
    pairs: &[(&str, &str)],
    expect: &str,
) -> Answer {
    macro_rules! run {
        ($request:ident, |$q:ident| $set:expr) => {{
            {
                let mut p = $request.get();
                p.set_command(command);
                p.set_record(record);
                let mut args = p.reborrow().init_args(u32::try_from(pairs.len()).unwrap());
                for (i, (k, v)) in pairs.iter().enumerate() {
                    let mut a = args.reborrow().get(u32::try_from(i).unwrap());
                    a.set_path(k);
                    a.set_text(v);
                }
                let $q = &mut p;
                let () = $set;
            }
            let answer = $request.send().promise.await.unwrap();
            let answer = answer.get().unwrap();
            let text = |r: capnp::Result<capnp::text::Reader<'_>>| r.unwrap().to_string().unwrap();
            Answer {
                failed: answer.get_failed(),
                kind: text(answer.get_problem().unwrap().get_type()),
                detail: text(answer.get_problem().unwrap().get_detail()),
                record: text(answer.get_result().unwrap().get_record()),
                text: text(answer.get_result().unwrap().get_text()),
            }
        }};
    }
    if expect.is_empty() {
        let mut request = source.invoke_request();
        run!(request, |_q| ())
    } else {
        let mut request = source.invoke_if_request();
        run!(request, |q| q.set_expect(expect))
    }
}

/// One record: id, the commands it may run, the values by field name, the revision.
pub type Row = (String, Vec<String>, Vec<(String, String)>, String);

/// One page: rows, the commands of the set, the exact total and the cursor of the next page.
pub struct Shown {
    pub rows: Vec<Row>,
    pub may: Vec<String>,
    pub total: Option<u64>,
    pub next: String,
}

pub fn field<'a>(row: &'a Row, name: &str) -> &'a str {
    row.2
        .iter()
        .find(|(p, _)| p == name)
        .map_or("", |(_, t)| t.as_str())
}

pub async fn page_with(
    source: &form_source::Client,
    form: &str,
    scope: &str,
    cursor: &str,
    limit: u32,
) -> Result<Shown, capnp::Error> {
    let mut request = source.page_request();
    {
        let mut p = request.get();
        p.set_form(form);
        p.set_scope(scope);
        p.set_limit(limit);
        p.init_cursor().set_opaque(cursor.as_bytes());
    }
    let answer = request.send().promise.await?;
    let answer = answer.get()?;
    let next = String::from_utf8(answer.get_next()?.get_opaque()?.to_vec()).unwrap();
    let page = answer.get_page()?;
    let texts = |l: capnp::text_list::Reader<'_>| {
        l.iter()
            .map(|t| t?.to_string().map_err(capnp::Error::from))
            .collect::<capnp::Result<Vec<_>>>()
    };
    let mut rows = Vec::new();
    for r in page.get_records()? {
        let values = r
            .get_values()?
            .iter()
            .map(|v| Ok((v.get_path()?.to_string()?, v.get_text()?.to_string()?)))
            .collect::<capnp::Result<Vec<_>>>()?;
        rows.push((
            r.get_id()?.to_string()?,
            texts(r.get_may()?)?,
            values,
            r.get_revision()?.to_string()?,
        ));
    }
    Ok(Shown {
        rows,
        may: texts(page.get_may()?)?,
        total: page.get_has_total().then(|| page.get_total()),
        next,
    })
}

pub const ROWS: &str = "rows@1.0.0";
pub const RECORD: &str = "single-record@1.2.0";
/// The work the scenarios make: a refusal must never contain its title.
pub const CREATE: [(&str, &str); 3] = [
    ("name", " Dawn at the lake "),
    ("kind", "photograph"),
    ("license", "CC-BY-4.0"),
];

macro_rules! connected {
    ($s:ident, $body:block) => {{
        let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
        LocalSet::new()
            .run_until(async {
                let (socket, _stop) = serve(dir.path(), me(), fs_rpc::OsUserIsPerson).await;
                let c = fs_rpc::connect::<form_source::Client>(&socket)
                    .await
                    .unwrap();
                let $s = &c.client;
                $body
            })
            .await;
    }};
}

/// The arguments of `image.attach` for a stored sample file (`sha` picks which one).
pub fn attach_args(sha: u8) -> Vec<(String, String)> {
    vec![
        ("image".to_owned(), "picture.dawn".to_owned()),
        (
            "file.iri".to_owned(),
            format!("https://example.org/files/{sha}"),
        ),
        ("file.sha256".to_owned(), format!("{sha:02x}").repeat(32)),
        ("file.media-type".to_owned(), "image/png".to_owned()),
    ]
}

/// The pairs as the borrowed form `invoke` takes.
pub fn borrowed(pairs: &[(String, String)]) -> Vec<(&str, &str)> {
    pairs
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect()
}
