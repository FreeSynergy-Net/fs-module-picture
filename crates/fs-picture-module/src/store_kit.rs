//! The rows every store of the port `Pictures` must pass. A crate that implements the port runs them on its own store.
//!
//! Pattern: Conformance Kit (Template Method) - one function runs every row on fresh stores; the rows say what the port promises
//! (including what it never tells another person) and nothing about where the pictures live. Behind the feature `conformance`.

use std::future::Future;
use std::sync::Arc;

use fs_kernel_decision::Ruling;
use fs_kernel_storage::Entry;
use fs_kernel_types::FileRef;

#[path = "store_rows_files.rs"]
mod rows_files;
#[path = "store_rows_more.rs"]
mod rows_more;

use crate::kit::{code, sample_entry};
use crate::{
    Handles, ImageName, NamedLicense, Photograph, Picture, PictureCode, PictureName, Pictures,
};

pub(crate) fn work(title: &str) -> Picture {
    Picture::new(
        Arc::new(Photograph),
        PictureName::new(title).expect("a title"),
    )
}

pub(crate) fn image(text: &str) -> ImageName {
    ImageName::parse(text).expect("a valid image name")
}

pub(crate) fn file_of(entry: &Entry) -> FileRef {
    entry.file_ref.clone().expect("a sample has a file")
}

pub(crate) fn won<T>(verdict: Ruling<T, crate::Refusal>) -> T {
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
    rows_more::another_persons_work_is_no_work(&make().await).await;
    attach_takes_an_image_once(&make().await).await;
    a_stale_revision_changes_nothing(&make().await).await;
    rows_more::two_owners_with_the_same_bytes_have_two_works(&make().await).await;
    rows_more::replace_keeps_the_image(&make().await).await;
    rows_more::detach_keeps_the_bytes(&make().await).await;
    rows_files::unreachable_files_are_never_not_there(&make().await).await;
    rows_files::a_file_the_reachable_files_lack_is_unknown(&make().await).await;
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
