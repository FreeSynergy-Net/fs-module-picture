//! More rows of the store kit: privacy (a foreign work is no work), two owners, replace and detach.
//!
//! Pattern: Conformance Kit (Template Method) - the rows run from [`super::run`].

use std::sync::Arc;

use super::{file_of, image, won, work};
use crate::kit::{code, sample_entry};
use crate::{
    Handles, Painting, Picture, PictureCode, PictureId, PictureName, Pictures, StatByRef,
    StoredPicture,
};

pub(super) async fn another_persons_work_is_no_work<S: Pictures>(h: &Handles<S>) {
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

pub(super) async fn two_owners_with_the_same_bytes_have_two_works<S: Pictures>(h: &Handles<S>) {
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

pub(super) async fn replace_keeps_the_image<S: Pictures>(h: &Handles<S>) {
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

pub(super) async fn detach_keeps_the_bytes<S: Pictures>(h: &Handles<S>) {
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
