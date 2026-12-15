//! The no of this crate, in the decision standard.
//!
//! Pattern: Result Object - a verdict is a `Ruling` of `fs-kernel-decision`; the reason answers for itself (`Why`). A refusal
//! is a code and nothing else: no file name, no path, no title of a work, never the existence of someone else's object.

use fs_kernel_decision::{ProblemKind, ReasonCode, Ruling, Status, Why};
use fs_kernel_registry::Keyed;
use fs_kernel_types::coded::ErrorCode;
use fs_kernel_types::contract_name::CheckedName;

/// What is wrong, as codes (ADR 0057); the program words them from its text objects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PictureCode {
    /// The stored file is not an image (its media type is not `image/*`, or it has none).
    NotAnImage,
    /// No such object for the caller: the same code for a missing object and for one of someone else.
    UnknownObject,
    /// The replace named a revision that is no longer the current one.
    StaleRevision,
    /// A stored record that does not have the fields its kind needs, or a kind no object is registered for.
    BadRecord,
    /// The work holds as many images as its limit allows.
    TooManyImages,
    /// The work already has an image in this medium, or a record of this name.
    DuplicateImage,
}

impl ErrorCode for PictureCode {
    const PREFIX: &'static str = "picture-error-";

    const ALL: &'static [Self] = &[
        Self::NotAnImage,
        Self::UnknownObject,
        Self::StaleRevision,
        Self::BadRecord,
        Self::TooManyImages,
        Self::DuplicateImage,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::NotAnImage => "not-an-image",
            Self::UnknownObject => "unknown-object",
            Self::StaleRevision => "stale-revision",
            Self::BadRecord => "bad-record",
            Self::TooManyImages => "too-many-images",
            Self::DuplicateImage => "duplicate-image",
        }
    }
}

/// Pattern: Result Object - yes (with a result, `()` by default), or no with its [`Refusal`], or what is missing
/// (`Ruling::NotYet`).
pub type Verdict<T = ()> = Ruling<T, Refusal>;

/// Pattern: Value Object - why something is not allowed: one code of this crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal(PictureCode);

impl Refusal {
    /// The refusal with `code`.
    #[must_use]
    pub const fn new(code: PictureCode) -> Self {
        Self(code)
    }

    /// The code of this crate, to fail with.
    #[must_use]
    pub const fn picture_code(self) -> PictureCode {
        self.0
    }
}

/// Pattern: Strategy - the kind of problem "there is no such thing for you".
struct Absent;

impl Keyed for Absent {
    fn key(&self) -> &'static str {
        "not-found"
    }
}

impl ProblemKind for Absent {
    fn status(&self) -> Status {
        const STATUS: Status = Status::fixed(404);
        STATUS
    }
}

/// Pattern: Strategy - the kind of problem "the thing is there already, or not now".
struct Conflict;

impl Keyed for Conflict {
    fn key(&self) -> &'static str {
        "conflict"
    }
}

impl ProblemKind for Conflict {
    fn status(&self) -> Status {
        const STATUS: Status = Status::fixed(409);
        STATUS
    }
}

/// Pattern: Strategy - the kind of problem "what was handed in is not valid".
struct Invalid;

impl Keyed for Invalid {
    fn key(&self) -> &'static str {
        "invalid"
    }
}

impl ProblemKind for Invalid {
    fn status(&self) -> Status {
        const STATUS: Status = Status::fixed(422);
        STATUS
    }
}

/// Used only if a code name ever stopped being a dotted word; a test walks all codes.
const UNNAMED: ReasonCode = ReasonCode::fixed("picture.refused");

impl Why for Refusal {
    fn kind(&self) -> &'static dyn ProblemKind {
        // A closed set of three kinds of problem, matched in this one place.
        match self.0 {
            PictureCode::UnknownObject => &Absent,
            PictureCode::StaleRevision
            | PictureCode::TooManyImages
            | PictureCode::DuplicateImage => &Conflict,
            PictureCode::NotAnImage | PictureCode::BadRecord => &Invalid,
        }
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::parse(&format!("picture.{}", self.0.as_str())).unwrap_or(UNNAMED)
    }
}
