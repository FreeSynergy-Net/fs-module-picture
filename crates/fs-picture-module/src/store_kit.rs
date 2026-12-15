//! The rows every store of the port `Pictures` must pass. A crate that implements the port runs them on its own store.
//!
//! Pattern: Conformance Kit (Template Method) - one function runs every row on fresh stores; the rows say what the port promises
//! (including what it never tells another person) and nothing about where the pictures live. Behind the feature `conformance`.

use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use fs_kernel_decision::Ruling;
use fs_kernel_storage::Entry;
use fs_kernel_types::FileRef;

use crate::kit::{code, sample_entry};
use crate::{
    ImageName, NamedLicense, NotFound, Painting, Photograph, Picture, PictureCode, PictureId,
    PictureName, Pictures, StatByRef, StoredPicture,
};

/// The seam to the files of ONE person, for the rows: it knows exactly the files put into it, like the real seam which answers
/// a file of someone else as not found.
#[derive(Default)]
pub struct FakeFiles(Mutex<HashMap<[u8; 32], Entry>>);

impl FakeFiles {
    /// Puts a stored file into the person's files.
    ///
    /// # Panics
    /// Never: the lock is not held across a panic.
    pub fn put(&self, entry: &Entry) {
        if let Some(file) = &entry.file_ref {
            self.0
                .lock()
                .expect("lock")
                .insert(file.sha256, entry.clone());
        }
    }
}

#[async_trait]
impl StatByRef for FakeFiles {
    async fn stat_by_ref(&self, file: &FileRef) -> Result<Entry, NotFound> {
        self.0
            .lock()
            .expect("lock")
            .get(&file.sha256)
            .cloned()
            .ok_or(NotFound)
    }
}

/// What a store hands the kit: two handles over ONE fresh backing (the first acts for person A, the second for person B) and the
/// files each of them can see.
pub struct Handles<S> {
    /// The store of person A.
    pub a: S,
    /// The store of person B.
    pub b: S,
    /// The seam of person A, the one `a` was given.
    pub files_a: Arc<FakeFiles>,
    /// The seam of person B, the one `b` was given.
    pub files_b: Arc<FakeFiles>,
}

fn work(title: &str) -> Picture {
    Picture::new(
        Arc::new(Photograph),
        PictureName::new(title).expect("a title"),
    )
}

fn image(text: &str) -> ImageName {
    ImageName::parse(text).expect("a valid image name")
}

fn file_of(entry: &Entry) -> FileRef {
    entry.file_ref.clone().expect("a sample has a file")
}

fn won<T>(verdict: Ruling<T, crate::Refusal>) -> T {
    verdict.granted().expect("a yes")
}

/// Runs every row. `make` gives, asynchronously, fresh [`Handles`] each time it is called.
///
/// # Panics
/// A row that the store does not meet.
pub async fn run<S, F, Fut>(make: F)
where
    S: Pictures,
    F: Fn() -> Fut,
    Fut: Future<Output = Handles<S>>,
{
    created_reads_back(&make().await).await;
    list_is_only_the_callers_own_and_pages(&make().await).await;
    another_persons_work_is_no_work(&make().await).await;
    attach_takes_an_image_once(&make().await).await;
    a_stale_revision_changes_nothing(&make().await).await;
    two_owners_with_the_same_bytes_have_two_works(&make().await).await;
    replace_keeps_the_image(&make().await).await;
    detach_keeps_the_bytes(&make().await).await;
}

async fn created_reads_back<S: Pictures>(h: &Handles<S>) {
    let license = Arc::new(NamedLicense::parse("CC-BY-4.0").expect("a license"));
    let made = won(h.a.create(work("Sunset").licensed(license)).await);
    assert!(made.image.is_none() && made.depiction.is_none());
    let read = won(h.a.get(&made.id).await);
    assert_eq!(read.revision, made.revision);
    assert_eq!(read.picture.name().as_str(), "Sunset");
    assert_eq!(read.picture.kind().name().to_string(), "Photograph");
    assert_eq!(
        read.picture
            .license()
            .name()
            .map(ToString::to_string)
            .as_deref(),
        Some("CC-BY-4.0")
    );
    let plain = won(h.a.create(work("Plain")).await);
    assert!(
        plain.picture.license().name().is_none(),
        "no license given stays none"
    );
}

async fn list_is_only_the_callers_own_and_pages<S: Pictures>(h: &Handles<S>) {
    for title in ["One", "Two", "Three"] {
        won(h.a.create(work(title)).await);
    }
    won(h.b.create(work("Theirs")).await);
    let first = won(h.a.list(None, 2).await);
    assert_eq!(first.items.len(), 2);
    let rest = won(h.a.list(first.next, 2).await);
    assert_eq!(rest.items.len(), 1);
    assert!(rest.next.is_none());
    let titles: Vec<_> = first
        .items
        .iter()
        .chain(&rest.items)
        .map(|s| s.picture.name().as_str().to_owned())
        .collect();
    assert_eq!(
        titles,
        ["One", "Two", "Three"],
        "own works only, in the order they were made"
    );
}

async fn another_persons_work_is_no_work<S: Pictures>(h: &Handles<S>) {
    let theirs = won(h.b.create(work("Private")).await);
    let entry = sample_entry(1, 1, Some("image/png"), Some(5));
    h.files_a.put(&entry);
    let nobody = won(h.a.create(work("Mine")).await).id;
    let missing = PictureId::parse("01900000-0000-7000-8000-0000000000ff").expect("an id");
    // Every call on a foreign id answers exactly like the same call on an id that does not exist.
    for id in [&theirs.id, &missing] {
        assert_eq!(code(&h.a.get(id).await), Some(PictureCode::UnknownObject));
        assert_eq!(
            code(
                &h.a.attach_image(id, theirs.revision, image("picture.x"), file_of(&entry))
                    .await
            ),
            Some(PictureCode::UnknownObject)
        );
        assert_eq!(
            code(&h.a.detach_image(id, theirs.revision).await),
            Some(PictureCode::UnknownObject)
        );
        assert_eq!(
            code(&h.a.replace(id, theirs.revision, work("Taken")).await),
            Some(PictureCode::UnknownObject)
        );
    }
    let still = won(h.b.get(&theirs.id).await);
    assert_eq!(
        still.picture.name().as_str(),
        "Private",
        "nothing of theirs changed"
    );
    assert_ne!(nobody, theirs.id);
}

async fn attach_takes_an_image_once<S: Pictures>(h: &Handles<S>) {
    let png = sample_entry(1, 1, Some("image/png"), Some(2048));
    let text = sample_entry(1, 2, Some("text/plain"), Some(5));
    let foreign = sample_entry(2, 3, Some("image/png"), Some(5));
    h.files_a.put(&png);
    h.files_a.put(&text);
    h.files_b.put(&foreign);
    let made = won(h.a.create(work("Pic")).await);
    // Not an image; and a file of someone else, and a file that is not there, answer alike.
    assert_eq!(
        code(
            &h.a.attach_image(&made.id, made.revision, image("picture.t"), file_of(&text))
                .await
        ),
        Some(PictureCode::NotAnImage)
    );
    let absent = file_of(&sample_entry(1, 99, Some("image/png"), Some(1)));
    for file in [file_of(&foreign), absent] {
        assert_eq!(
            code(
                &h.a.attach_image(&made.id, made.revision, image("picture.f"), file)
                    .await
            ),
            Some(PictureCode::UnknownObject)
        );
    }
    let attached = won(h
        .a
        .attach_image(&made.id, made.revision, image("picture.pic"), file_of(&png))
        .await);
    assert_ne!(attached.revision, made.revision);
    let record = attached.image.as_ref().expect("the record");
    assert_eq!(record.encoding_format().as_str(), "image/png");
    assert_eq!(
        record.content_size().expect("a size").unit.to_string(),
        "ucum:By"
    );
    assert!(
        attached.depiction.is_some(),
        "the work names its image through a depiction"
    );
    assert_eq!(
        code(
            &h.a.attach_image(
                &made.id,
                attached.revision,
                image("picture.two"),
                file_of(&png)
            )
            .await
        ),
        Some(PictureCode::DuplicateImage)
    );
}

async fn a_stale_revision_changes_nothing<S: Pictures>(h: &Handles<S>) {
    let png = sample_entry(1, 1, Some("image/png"), Some(10));
    h.files_a.put(&png);
    let made = won(h.a.create(work("Stale")).await);
    let moved = won(h.a.replace(&made.id, made.revision, work("Moved")).await);
    for verdict in [
        h.a.replace(&made.id, made.revision, work("Late")).await,
        h.a.detach_image(&made.id, made.revision).await,
        h.a.attach_image(
            &made.id,
            made.revision,
            image("picture.late"),
            file_of(&png),
        )
        .await,
    ] {
        assert_eq!(code(&verdict), Some(PictureCode::StaleRevision));
    }
    let now = won(h.a.get(&made.id).await);
    assert_eq!(now.revision, moved.revision);
    assert_eq!(now.picture.name().as_str(), "Moved");
    assert!(now.image.is_none());
}

async fn two_owners_with_the_same_bytes_have_two_works<S: Pictures>(h: &Handles<S>) {
    let mine = sample_entry(1, 7, Some("image/png"), Some(9));
    let theirs = sample_entry(2, 7, Some("image/png"), Some(9));
    h.files_a.put(&mine);
    h.files_b.put(&theirs);
    let a = won(h.a.create(work("Same")).await);
    let b = won(h.b.create(work("Same")).await);
    assert_ne!(a.id, b.id, "two owners, two works");
    won(h
        .a
        .attach_image(&a.id, a.revision, image("picture.same"), file_of(&mine))
        .await);
    let b_now = won(h.b.get(&b.id).await);
    assert!(
        b_now.image.is_none(),
        "the image of one owner is not the work of the other"
    );
    won(h
        .b
        .attach_image(&b.id, b.revision, image("picture.same"), file_of(&theirs))
        .await);
    assert!(won(h.a.get(&a.id).await).image.is_some());
}

async fn replace_keeps_the_image<S: Pictures>(h: &Handles<S>) {
    let png = sample_entry(1, 1, Some("image/png"), Some(10));
    h.files_a.put(&png);
    let made = won(h.a.create(work("Before")).await);
    let with = won(h
        .a
        .attach_image(
            &made.id,
            made.revision,
            image("picture.keep"),
            file_of(&png),
        )
        .await);
    let painting = Picture::new(
        Arc::new(Painting),
        PictureName::new("After").expect("a title"),
    );
    let changed = won(h.a.replace(&with.id, with.revision, painting).await);
    assert_eq!(changed.picture.name().as_str(), "After");
    assert_eq!(changed.picture.kind().name().to_string(), "Painting");
    assert_eq!(changed.image, with.image, "the image stays");
}

async fn detach_keeps_the_bytes<S: Pictures>(h: &Handles<S>) {
    let png = sample_entry(1, 1, Some("image/png"), Some(10));
    h.files_a.put(&png);
    let made = won(h.a.create(work("Detach")).await);
    let with = won(h
        .a
        .attach_image(
            &made.id,
            made.revision,
            image("picture.gone"),
            file_of(&png),
        )
        .await);
    let without: StoredPicture = won(h.a.detach_image(&with.id, with.revision).await);
    assert!(without.image.is_none() && without.depiction.is_none());
    assert!(
        h.files_a.stat_by_ref(&file_of(&png)).await.is_ok(),
        "the stored file is untouched"
    );
    // The work takes an image again, and a detach without an image changes nothing.
    let again = won(h.a.detach_image(&without.id, without.revision).await);
    assert_eq!(again.revision, without.revision);
    won(h
        .a
        .attach_image(
            &again.id,
            again.revision,
            image("picture.back"),
            file_of(&png),
        )
        .await);
}
