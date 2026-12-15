//! The picture service end to end: create, list, open, change with the revision, attach and remove an image, a stale change.
//!
//! Pattern: Scenario test - a real `Guarded<PictureCore>` over the object store in memory, called over the socket like a frontend.
#![cfg(unix)]

#[macro_use]
mod common;

use std::sync::Arc;

use common::{
    CREATE, RECORD, ROWS, attach_args, borrowed, field, invoke, me, page_with, serve, serve_files,
};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_picture_module::FakeFiles;
use fs_picture_module::kit::sample_entry;
use fs_rpc::OsUserIsPerson;
use tokio::task::LocalSet;

#[tokio::test(flavor = "current_thread")]
async fn a_work_is_made_listed_opened_and_changed_with_its_revision() {
    connected!(s, {
        let made = invoke(s, "picture.create", "", &CREATE, "").await;
        assert!(!made.failed, "{made:?}");
        assert_eq!(made.text, "picture-created");

        let list = page_with(s, ROWS, "all", "", 0).await.unwrap();
        assert_eq!(list.may, ["picture.create"]);
        assert_eq!(list.rows.len(), 1);
        let row = &list.rows[0];
        assert_eq!(row.0, made.record);
        assert_eq!(field(row, "name"), "Dawn at the lake");
        assert_eq!(field(row, "kind"), "Photograph");
        assert_eq!(field(row, "license"), "CC-BY-4.0");
        assert_eq!(row.3, "1");

        let open = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
        assert_eq!(field(&open.rows[0], "image"), "");
        assert!(open.rows[0].1.contains(&"image.attach".to_owned()));

        let changed = invoke(
            s,
            "picture.update",
            &made.record,
            &[("name", "Dusk"), ("kind", "painting")],
            &open.rows[0].3,
        )
        .await;
        assert!(!changed.failed, "{changed:?}");
        let again = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
        assert_eq!(field(&again.rows[0], "name"), "Dusk");
        assert_eq!(field(&again.rows[0], "kind"), "Painting");
        assert_eq!(
            field(&again.rows[0], "license"),
            "CC-BY-4.0",
            "what was not named stays"
        );
        assert_eq!(again.rows[0].3, "2");

        let found = invoke(s, "picture.get", &made.record, &[], "").await;
        assert!(!found.failed && found.text == "picture-found", "{found:?}");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn the_list_pages_with_a_cursor() {
    connected!(s, {
        for _ in 0..3 {
            assert!(!invoke(s, "picture.create", "", &CREATE, "").await.failed);
        }
        let first = page_with(s, ROWS, "all", "", 2).await.unwrap();
        assert_eq!(first.rows.len(), 2);
        assert_ne!(first.next, "");
        let rest = page_with(s, ROWS, "all", &first.next, 2).await.unwrap();
        assert_eq!(rest.rows.len(), 1);
        assert_eq!(rest.next, "");
        let said = invoke(s, "picture.list", "", &[("limit", "2")], "").await;
        assert_eq!(said.text, "picture-list:2:more");
        assert_eq!(said.record, first.next);
    });
}

#[tokio::test(flavor = "current_thread")]
async fn an_image_is_attached_once_and_taken_away() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    let files = Arc::new(FakeFiles::default());
    files.put(&sample_entry(1, 1, Some("image/png"), Some(2048)));
    files.put(&sample_entry(1, 2, Some("text/plain"), Some(10)));
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve_files(dir.path(), me(), OsUserIsPerson, files).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let s = &c.client;
            let made = invoke(s, "picture.create", "", &CREATE, "").await;
            let args = attach_args(1);
            let attached = invoke(s, "image.attach", &made.record, &borrowed(&args), "1").await;
            assert!(!attached.failed, "{attached:?}");
            let open = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
            assert_eq!(field(&open.rows[0], "image"), "picture.dawn");
            assert!(open.rows[0].1.contains(&"image.remove".to_owned()));

            let twice = invoke(s, "image.attach", &made.record, &borrowed(&args), "2").await;
            assert!(
                twice.failed && twice.kind == "form-source-conflict",
                "{twice:?}"
            );
            let removed = invoke(s, "image.remove", &made.record, &[], "2").await;
            assert!(!removed.failed, "{removed:?}");
            let bare = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
            assert_eq!(field(&bare.rows[0], "image"), "");

            let text = attach_args(2);
            let refused = invoke(s, "image.attach", &made.record, &borrowed(&text), "3").await;
            assert!(
                refused.failed && refused.detail.contains("not-an-image"),
                "{refused:?}"
            );
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_bad_kind_and_a_missing_revision_are_refused_with_the_field_only() {
    connected!(s, {
        let bad_kind = invoke(
            s,
            "picture.create",
            "",
            &[("name", "x"), ("kind", "sculpture")],
            "",
        )
        .await;
        assert!(
            bad_kind.failed && bad_kind.kind == "form-source-bad-arguments",
            "{bad_kind:?}"
        );
        let made = invoke(s, "picture.create", "", &CREATE, "").await;
        let no_revision = invoke(s, "picture.update", &made.record, &[("name", "q")], "").await;
        assert!(no_revision.failed, "{no_revision:?}");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_file_the_files_do_not_know_is_an_unknown_record() {
    // The default `serve` has no file in its files: every attach is an unknown record, like a file of someone else.
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path(), me(), OsUserIsPerson).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let s = &c.client;
            let made = invoke(s, "picture.create", "", &CREATE, "").await;
            let args = attach_args(9);
            let said = invoke(s, "image.attach", &made.record, &borrowed(&args), "1").await;
            assert!(
                said.failed && said.kind == "form-source-unknown-record",
                "{said:?}"
            );
        })
        .await;
}
