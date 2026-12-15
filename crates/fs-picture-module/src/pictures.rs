//! The port of the pictures: what the module needs from a store, and nothing about where the pictures live.
//!
//! Pattern: Repository - one async trait; the object-model store (PI-1c) and a memory store stand behind it. A store acts for ONE
//! person: every call sees only that person's works and image records. There is no delete in slice 1: a delete without the
//! generic trash would lose data.

use async_trait::async_trait;
use fs_kernel_types::variants::Depiction;
use fs_kernel_types::{FileRef, Page, PageCursor, Revision, Utc};

use crate::{ImageName, ImageRecord, Picture, PictureId, Verdict};

/// A work as the store keeps it: with its id, its revision (the `rev` of the record), the time of the last write and its
/// image record, if one is attached.
#[derive(Debug)]
pub struct StoredPicture {
    /// The id of the record.
    pub id: PictureId,
    /// The revision now; a replace names the one it was read at.
    pub revision: Revision,
    /// When it was last written (the clock of the store).
    pub updated: Utc,
    /// The work.
    pub picture: Picture,
    /// The image record the work names, if any (the facts are the store's, read from the stored file).
    pub image: Option<ImageRecord>,
    /// The depiction of the work (its media by medium), if an image is attached.
    pub depiction: Option<Depiction>,
}

/// Pattern: Repository - the works of one person. Every call is one unit: it happens whole or not at all. Every answer is a
/// [`Verdict`]: yes with the result, no with a code (`unknown-object` alike for a missing and a foreign object), or what is
/// missing.
#[async_trait]
pub trait Pictures: Send + Sync {
    /// Keeps a new work; its revision is the first.
    async fn create(&self, picture: Picture) -> Verdict<StoredPicture>;

    /// One work of the caller.
    async fn get(&self, id: &PictureId) -> Verdict<StoredPicture>;

    /// A page of the caller's own works, in the order they were made; `after` continues a page, `take` is how many at most.
    async fn list(&self, after: Option<PageCursor>, take: usize) -> Verdict<Page<StoredPicture>>;

    /// Ties the stored file `content` to the work `id` as its image record `image`, if the work is still at `expect`.
    ///
    /// The module asks the storage seam ([`StatByRef`](crate::StatByRef)) for the facts of `content` and the released media
    /// kit whether they fit `ImageObject`; the caller types no fact. Refusals: `unknown-object` (the work, or the file, alike
    /// for foreign and missing), `not-an-image`, `stale-revision`, `duplicate-image`. Files that cannot be asked are a not-yet
    /// that waits for `files-unreachable` ([`PictureCode::waited_for`](crate::PictureCode::waited_for)), never `unknown-object`.
    async fn attach_image(
        &self,
        id: &PictureId,
        expect: Revision,
        image: ImageName,
        content: FileRef,
    ) -> Verdict<StoredPicture>;

    /// Takes the image record away from the work `id`, if the work is still at `expect`. The work stays and so do the stored
    /// bytes (this is no delete). A work without an image answers yes and stays as it is (no write, same revision).
    async fn detach_image(&self, id: &PictureId, expect: Revision) -> Verdict<StoredPicture>;

    /// Replaces the title, kind and license statement of a work of the caller if it is still at `expect`; the image stays.
    async fn replace(
        &self,
        id: &PictureId,
        expect: Revision,
        picture: Picture,
    ) -> Verdict<StoredPicture>;
}
