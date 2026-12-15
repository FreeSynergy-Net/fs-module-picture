//! The picture service at the door: an unknown id and a garbled scope answer alike, no refusal names the title, and a bot and
//! another person are refused.
//!
//! Pattern: Scenario test - a real `Guarded<PictureCore>` over the object store in memory, called over the socket like a frontend.
#![cfg(unix)]

#[macro_use]
mod common;

use common::{CREATE, RECORD, ROWS, invoke, me, page_with, serve};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::AllBots;
use tokio::task::LocalSet;

#[tokio::test(flavor = "current_thread")]
async fn an_unknown_id_and_a_garbled_scope_answer_alike_and_no_refusal_names_the_title() {
    connected!(s, {
        let made = invoke(s, "picture.create", "", &CREATE, "").await;
        let nowhere = "01900000-0000-7000-8000-0000000000ff";
        let unknown = invoke(s, "picture.get", nowhere, &[], "").await;
        let other = invoke(
            s,
            "picture.get",
            "01900000-0000-7000-8000-0000000000fe",
            &[],
            "",
        )
        .await;
        let garbled = page_with(s, RECORD, "not-an-id", "", 0).await;
        assert!(
            unknown.failed && unknown.kind == "form-source-unknown-record",
            "{unknown:?}"
        );
        assert_eq!(unknown, other, "two unknown ids answer the same");
        assert!(garbled.is_err());
        let stale = invoke(s, "picture.update", &made.record, &[("name", "q")], "9").await;
        assert!(stale.failed && stale.kind == "form-source-conflict");
        for refusal in [&unknown, &stale] {
            let said = format!("{} {}", refusal.kind, refusal.detail);
            assert!(
                !said.contains("Dawn") && !said.contains("CC-BY"),
                "a refusal named the work: {said}"
            );
        }
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_bot_and_another_person_are_refused_at_the_door() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path(), me(), AllBots).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let made = invoke(&c.client, "picture.create", "", &CREATE, "").await;
            assert!(
                made.failed && made.kind == "form-source-forbidden",
                "{made:?}"
            );
            assert!(page_with(&c.client, ROWS, "all", "", 0).await.is_err());
        })
        .await;
    let other_dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            // The connection says the caller is a person who is not the owner of the module.
            let (socket, _stop) =
                common::serve_as_stranger(other_dir.path(), common::other()).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let made = invoke(&c.client, "picture.create", "", &CREATE, "").await;
            assert!(
                made.failed && made.kind == "form-source-forbidden",
                "{made:?}"
            );
            // A page of someone else is an empty page: the rules hide that anything is there.
            let seen = page_with(&c.client, ROWS, "all", "", 0).await.unwrap();
            assert!(
                seen.rows.is_empty() && seen.may.is_empty(),
                "a stranger saw something"
            );
        })
        .await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_rows_page_names_no_other_scope_and_a_bad_cursor_is_refused() {
    connected!(s, {
        assert!(page_with(s, ROWS, "someone-else", "", 0).await.is_err());
        assert!(page_with(s, ROWS, "all", "garbage", 0).await.is_err());
    });
}
