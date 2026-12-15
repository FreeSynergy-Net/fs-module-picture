//! The ids of this crate.
//!
//! Pattern: Value Object - the id of a record is an object from the edge on; text is turned into it once, with the check inside.

use std::fmt;

use fs_kernel_types::{ObjectId, TypeProblem};

/// Pattern: Value Object - the id of one work (the id of its record).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PictureId(ObjectId);

impl PictureId {
    /// The id of the object `id`.
    #[must_use]
    pub const fn new(id: ObjectId) -> Self {
        Self(id)
    }

    /// The object id, for the store.
    #[must_use]
    pub const fn object(self) -> ObjectId {
        self.0
    }

    /// The id a text names (the hyphenated form, or `urn:uuid:` in front); the edge turns text into the object once.
    ///
    /// # Errors
    /// `BadId`: the text is no id of an object.
    pub fn parse(text: &str) -> Result<Self, TypeProblem> {
        text.trim().parse().map(Self)
    }
}

impl fmt::Display for PictureId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}
