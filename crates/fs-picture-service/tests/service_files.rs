//! Tag gate K1: when the files cannot be asked, `image.attach` says they cannot be reached (`unavailable` 503) and never that
//! the file is not there (`unknown-record`); one row per way the seam can fail: a failing seam, a seam that is not connected, and a
//! seam that does not answer in time. The work stays as it was.
//!
//! Pattern: Scenario test - a real `Guarded<PictureCore>` over the object store in memory, called over the socket like a frontend.
#![cfg(unix)]

#[allow(unused_macros)] // `connected!` serves the other test files; these rows build their own seam
mod common;

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use common::{CREATE, attach_args, borrowed, invoke, me, serve_files, serve_seam};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_storage::Entry;
use fs_kernel_types::FileRef;
use fs_picture_module::kit::sample_entry;
use fs_picture_module::{FakeFiles, NoEntry, StatByRef};
use fs_picture_service::{FilesNotConnected, FilesWait, FilesWithin};
use fs_rpc::OsUserIsPerson;
use tokio::task::LocalSet;

/// A seam that never answers.
struct Silent;

#[async_trait]
impl StatByRef for Silent {
    async fn stat_by_ref(&self, _file: &FileRef) -> Result<Entry, NoEntry> {
        std::future::pending().await
    }
}

/// Attaches the sample file 1 to a new work over `files` and checks that the person is told the files cannot be reached, and
/// that the work did not change.
async fn attach_says_unreachable(files: Arc<dyn StatByRef>) {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve_seam(dir.path(), me(), OsUserIsPerson, files).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let s = &c.client;
            let made = invoke(s, "picture.create", "", &CREATE, "").await;
            let args = attach_args(1);
            let said = invoke(s, "image.attach", &made.record, &borrowed(&args), "1").await;
            assert!(said.failed, "{said:?}");
            // The kind the person is told: not reachable now (503), never `unknown-record` ("not there"). The door of fs-rpc
            // sends a server-side refusal (500 and up) with its word and status only, so the code `files-unreachable` stays
            // inside (checked in `errors.rs`).
            assert_eq!(said.kind, "form-source-unavailable", "{said:?}");
            assert_ne!(said.kind, "form-source-unknown-record");
            assert!(said.detail.is_empty(), "{said:?}");
            // Nothing was written: the work still answers at revision 1 (the same refusal again, not `stale-revision`).
            let again = invoke(s, "image.attach", &made.record, &borrowed(&args), "1").await;
            assert_eq!(again.kind, said.kind, "{again:?}");
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_failing_seam_says_the_files_cannot_be_reached() {
    let files = Arc::new(FakeFiles::default());
    files.put(&sample_entry(1, 1, Some("image/png"), Some(10)));
    files.cut();
    attach_says_unreachable(files).await;
}

#[tokio::test(flavor = "current_thread")]
async fn files_not_connected_say_they_cannot_be_reached() {
    attach_says_unreachable(Arc::new(FilesWithin::new(
        Arc::new(FilesNotConnected),
        FilesWait::standard(),
    )))
    .await;
}

#[tokio::test(flavor = "current_thread")]
async fn files_that_do_not_answer_in_time_cannot_be_reached() {
    attach_says_unreachable(Arc::new(FilesWithin::new(
        Arc::new(Silent),
        FilesWait::new(Duration::from_millis(20)),
    )))
    .await;
}

#[tokio::test(flavor = "current_thread")]
async fn the_deadline_passes_on_what_the_files_answer_in_time() {
    let files = Arc::new(FakeFiles::default());
    let png = sample_entry(1, 1, Some("image/png"), Some(10));
    files.put(&png);
    let within = FilesWithin::new(files, FilesWait::standard());
    assert!(
        within
            .stat_by_ref(png.file_ref.as_ref().unwrap())
            .await
            .is_ok()
    );
    let lacking = sample_entry(1, 9, Some("image/png"), Some(10));
    assert_eq!(
        within
            .stat_by_ref(lacking.file_ref.as_ref().unwrap())
            .await
            .unwrap_err(),
        NoEntry::NotFound
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_cut_seam_mended_attaches_the_file_it_had() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let files = Arc::new(FakeFiles::default());
            files.put(&sample_entry(1, 1, Some("image/png"), Some(10)));
            let (socket, _stop) =
                serve_files(dir.path(), me(), OsUserIsPerson, files.clone()).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let s = &c.client;
            let made = invoke(s, "picture.create", "", &CREATE, "").await;
            let args = attach_args(1);
            files.cut();
            let cut = invoke(s, "image.attach", &made.record, &borrowed(&args), "1").await;
            assert_eq!(cut.kind, "form-source-unavailable", "{cut:?}");
            files.mend();
            let attached = invoke(s, "image.attach", &made.record, &borrowed(&args), "1").await;
            assert!(!attached.failed, "{attached:?}");
        })
        .await;
}
