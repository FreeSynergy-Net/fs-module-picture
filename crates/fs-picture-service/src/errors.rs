//! A no of the port `Pictures` as the refusal of the contract.
//!
//! Pattern: Adapter - a `Verdict` of the port (yes, no with a code, or not yet) as the `Refusal` of the module contract, each with
//! its status. A reason is the code word and nothing else: no title, no file name, no path. A work of someone else and an unknown id
//! give the very same refusal (the store says `unknown-object` for both), so there is no oracle for what exists.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_decision::{Pending, Ruling};
use fs_kernel_interfaces::module::{Refusal, kinds};
use fs_picture_module::{PictureCode, Verdict};

use crate::forms::refuse;

/// The refusal for the code of the picture module.
fn refusal_of_code(code: PictureCode) -> Refusal {
    use fs_kernel_types::coded::ErrorCode as _;
    let word = code.as_str();
    let kind = match code {
        PictureCode::UnknownObject => kinds::UNKNOWN_RECORD,
        PictureCode::StaleRevision | PictureCode::DuplicateImage => kinds::CONFLICT,
        PictureCode::BadRecord => kinds::INTERNAL,
        PictureCode::FilesUnreachable => kinds::UNAVAILABLE,
        // not-an-image, too-many-images and a code a later version adds: the work was understood and refused.
        _ => kinds::REJECTED,
    };
    refuse(kind, word)
}

/// The refusal of a not-yet: `unavailable` with the code it waits for (`files-unreachable`: the files cannot be reached), or, for
/// a backend that could not answer, `unavailable` and no more.
fn refusal_of_wait(pending: &Pending) -> Refusal {
    use fs_kernel_types::coded::ErrorCode as _;
    PictureCode::waited_for(pending).map_or_else(
        || refuse(kinds::UNAVAILABLE, "the store cannot answer now"),
        |code| refuse(kinds::UNAVAILABLE, code.as_str()),
    )
}

/// The yes of a verdict, or its no / not-yet as the refusal of the contract (code words only; a backend that could not answer is
/// `unavailable` and says no more).
///
/// # Errors
/// The refusal for a no, for nothing and for what is missing.
pub(crate) fn through<T>(verdict: Verdict<T>) -> Result<T, Refusal> {
    match verdict {
        Ruling::Yes(result) => Ok(result),
        Ruling::No(why) => Err(refusal_of_code(why.picture_code())),
        Ruling::NotYet(pending) => Err(refusal_of_wait(&pending)),
        Ruling::Nothing => Err(refuse(kinds::REJECTED, "the module cannot take this now")),
    }
}

#[cfg(test)]
mod tests {
    use fs_kernel_decision::{Needed, Pending, Ruling};
    use fs_kernel_interfaces::module::kinds;
    use fs_kernel_types::coded::ErrorCode as _;
    use fs_picture_module::{NoEntry, PictureCode, Verdict};

    use super::through;

    #[test]
    fn unreachable_files_are_unavailable_with_their_code_never_unknown() {
        let verdict: Verdict = NoEntry::Unavailable.verdict();
        let refusal = through(verdict).unwrap_err();
        assert_eq!(*refusal.kind(), *kinds::UNAVAILABLE);
        assert_eq!(refusal.detail(), PictureCode::FilesUnreachable.as_str());
        let missing = through(NoEntry::NotFound.verdict::<()>()).unwrap_err();
        assert_eq!(*missing.kind(), *kinds::UNKNOWN_RECORD);
        assert_eq!(missing.detail(), PictureCode::UnknownObject.as_str());
    }

    #[test]
    fn a_store_that_cannot_answer_is_unavailable_without_a_code() {
        let verdict: Verdict = Ruling::NotYet(Pending::missing(Needed::unreadable()));
        let refusal = through(verdict).unwrap_err();
        assert_eq!(*refusal.kind(), *kinds::UNAVAILABLE);
        assert!(
            PictureCode::ALL
                .iter()
                .all(|code| refusal.detail() != code.as_str())
        );
    }
}
