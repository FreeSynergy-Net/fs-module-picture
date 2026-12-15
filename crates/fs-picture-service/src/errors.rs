//! A no of the port `Pictures` as the refusal of the contract.
//!
//! Pattern: Adapter - a `Verdict` of the port (yes, no with a code, or not yet) as the `Refusal` of the module contract, each with
//! its status. A reason is the code word and nothing else: no title, no file name, no path. A work of someone else and an unknown id
//! give the very same refusal (the store says `unknown-object` for both), so there is no oracle for what exists.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_decision::Ruling;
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
        // not-an-image, too-many-images and a code a later version adds: the work was understood and refused.
        _ => kinds::REJECTED,
    };
    refuse(kind, word)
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
        Ruling::NotYet(_) => Err(refuse(kinds::UNAVAILABLE, "the store cannot answer now")),
        Ruling::Nothing => Err(refuse(kinds::REJECTED, "the module cannot take this now")),
    }
}
