//! The one question this module asks storage.
//!
//! Pattern: Adapter (port) - the consumer's side of the storage contract: "what is the stored file behind this `FileRef`?".
//! Deviation: it mirrors a method that `fs-kernel-storage` does not have yet, so it is a private seam of this module.

use async_trait::async_trait;
use fs_kernel_decision::Ruling;
use fs_kernel_storage::Entry;
use fs_kernel_types::FileRef;

use crate::{PictureCode, Refusal, Verdict};

/// Pattern: Value Object over a closed set (Null answer) - why the seam gives no entry. Two outcomes, and they are never the
/// same: the file is not there FOR THE CALLER, or the files could not be asked at all. The distinction is decided in this
/// file only ([`NoEntry::verdict`]); outside code tells the answer to give a verdict and never matches on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NoEntry {
    /// There is no such stored file for the caller: the same answer for a file that does not exist and for one that belongs
    /// to someone else (no oracle for the existence of another person's file).
    NotFound,
    /// The files (the module or the storage behind the seam) could not be asked: not connected, failing, or no answer in
    /// time. Nothing is said about the file; it is never "not there".
    Unavailable,
}

impl NoEntry {
    /// The verdict of this answer: `unknown-object` for [`NoEntry::NotFound`]; for [`NoEntry::Unavailable`] a not-yet that
    /// waits for the files ([`PictureCode::FilesUnreachable`]), never a no.
    pub fn verdict<T>(self) -> Verdict<T> {
        match self {
            Self::NotFound => Ruling::No(Refusal::new(PictureCode::UnknownObject)),
            Self::Unavailable => Ruling::NotYet(PictureCode::FilesUnreachable.pending()),
        }
    }
}

/// Pattern: Adapter - temporary mirror of the additive method `stat_by_ref(&FileRef)` to be added to `fs-kernel-storage`
/// (card); deleted when it lands; NOT a new shared port. The caller's rights apply: an implementation acts for ONE person.
#[async_trait]
pub trait StatByRef: Send + Sync {
    /// The entry (media type, size, owner, file reference) of the stored file `file` of the caller.
    ///
    /// # Errors
    /// [`NoEntry::NotFound`], alike for a file of someone else and for one that is not there; [`NoEntry::Unavailable`] when
    /// the files could not be asked (an implementation never turns a failure into `NotFound`).
    async fn stat_by_ref(&self, file: &FileRef) -> Result<Entry, NoEntry>;
}
