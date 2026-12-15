//! How a call of the store stops.
//!
//! Pattern: Result Object - a call is a `Done`: its result, or a [`Stop`] (a no with its code, or a not-yet with what it waits
//! for, never with the text of a backend); [`verdict`] turns it into the decision standard's `Ruling` at the one edge of the port.

use fs_kernel_decision::{Needed, Pending, Ruling};
use fs_picture_module::{PictureCode, Refusal, Verdict};

/// Why a call stops: a no with its code, or a not-yet with what it waits for (a backend that could not answer, or the files that
/// could not be reached; never with the text of a backend).
pub(crate) enum Stop {
    No(PictureCode),
    Wait(Pending),
}

impl Stop {
    /// The store or another backend could not answer: the facts could not be read.
    pub(crate) fn unreadable() -> Self {
        Self::Wait(Pending::missing(Needed::unreadable()))
    }
}

pub(crate) type Done<T> = Result<T, Stop>;

pub(crate) fn verdict<T>(done: Done<T>) -> Verdict<T> {
    match done {
        Ok(result) => Ruling::Yes(result),
        Err(Stop::No(code)) => Ruling::No(Refusal::new(code)),
        Err(Stop::Wait(pending)) => Ruling::NotYet(pending),
    }
}

pub(crate) fn no<T>(code: PictureCode) -> Done<T> {
    Err(Stop::No(code))
}

pub(crate) fn stop_of(why: &fs_objects::Error) -> Stop {
    match why {
        fs_objects::Error::NotFound(_) => Stop::No(PictureCode::UnknownObject),
        _ => Stop::unreadable(),
    }
}

pub(crate) fn refused<T>(verdict: Verdict<T>) -> Done<T> {
    match verdict {
        Ruling::Yes(result) => Ok(result),
        Ruling::No(refusal) => no(refusal.picture_code()),
        Ruling::NotYet(pending) => Err(Stop::Wait(pending)),
        Ruling::Nothing => Err(Stop::unreadable()),
    }
}
