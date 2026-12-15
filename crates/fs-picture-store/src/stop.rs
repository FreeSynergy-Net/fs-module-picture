//! How a call of the store stops.
//!
//! Pattern: Result Object - a call is a `Done`: its result, or a [`Stop`] (a no with its code, or a backend that could not
//! answer, never with its text); [`verdict`] turns it into the decision standard's `Ruling` at the one edge of the port.

use fs_kernel_decision::{Needed, Pending, Ruling};
use fs_picture_module::{PictureCode, Refusal, Verdict};

/// Why a call stops: a no with its code, or a backend that could not answer (never with its text).
pub(crate) enum Stop {
    No(PictureCode),
    Unavailable,
}

pub(crate) type Done<T> = Result<T, Stop>;

pub(crate) fn verdict<T>(done: Done<T>) -> Verdict<T> {
    match done {
        Ok(result) => Ruling::Yes(result),
        Err(Stop::No(code)) => Ruling::No(Refusal::new(code)),
        Err(Stop::Unavailable) => Ruling::NotYet(Pending::missing(Needed::unreadable())),
    }
}

pub(crate) fn no<T>(code: PictureCode) -> Done<T> {
    Err(Stop::No(code))
}

pub(crate) fn stop_of(why: &fs_objects::Error) -> Stop {
    match why {
        fs_objects::Error::NotFound(_) => Stop::No(PictureCode::UnknownObject),
        _ => Stop::Unavailable,
    }
}

pub(crate) fn refused<T>(verdict: Verdict<T>) -> Done<T> {
    match verdict {
        Ruling::Yes(result) => Ok(result),
        Ruling::No(refusal) => no(refusal.picture_code()),
        Ruling::Nothing | Ruling::NotYet(_) => Err(Stop::Unavailable),
    }
}
