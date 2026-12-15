//! Rows of the store kit for the files seam: files that cannot be reached are never "not there" (tag gate K1).
//!
//! Pattern: Conformance Kit (Template Method) - the rows run from [`super::run`].

use fs_kernel_decision::Ruling;

use super::{file_of, image, won, work};
use crate::kit::{code, sample_entry};
use crate::{Handles, PictureCode, Pictures, Verdict};

/// The code a not-yet waits for, or `None` for any other answer.
fn waits_for<T>(verdict: &Verdict<T>) -> Option<PictureCode> {
    match verdict {
        Ruling::NotYet(pending) => PictureCode::waited_for(pending),
        _ => None,
    }
}

/// A file the files know is attached once they are reached again; while they cannot be reached, the attach waits for them
/// (never `unknown-object`) and the work stays as it was.
pub(super) async fn unreachable_files_are_never_not_there<S: Pictures>(h: &Handles<S>) {
    let png = sample_entry(1, 1, Some("image/png"), Some(10));
    h.files_a.put(&png);
    let made = won(h.a.create(work("Waiting")).await);
    h.files_a.cut();
    let cut =
        h.a.attach_image(
            &made.id,
            made.revision,
            image("picture.wait"),
            file_of(&png),
        )
        .await;
    assert_eq!(code(&cut), None, "unreachable files are never a no");
    assert_eq!(waits_for(&cut), Some(PictureCode::FilesUnreachable));
    let same = won(h.a.get(&made.id).await);
    assert_eq!(same.revision, made.revision, "nothing was written");
    assert!(same.image.is_none());
    h.files_a.mend();
    let with = won(h
        .a
        .attach_image(
            &made.id,
            made.revision,
            image("picture.wait"),
            file_of(&png),
        )
        .await);
    assert!(with.image.is_some(), "the file was there all the time");
}

/// While the files can be reached, a file they do not know stays `unknown-object` (the other side of the row above).
pub(super) async fn a_file_the_reachable_files_lack_is_unknown<S: Pictures>(h: &Handles<S>) {
    let made = won(h.a.create(work("Lacking")).await);
    let lacking = sample_entry(1, 9, Some("image/png"), Some(10));
    let answer =
        h.a.attach_image(
            &made.id,
            made.revision,
            image("picture.none"),
            file_of(&lacking),
        )
        .await;
    assert_eq!(code(&answer), Some(PictureCode::UnknownObject));
    assert_eq!(waits_for(&answer), None);
}
