//! The name of an image record.
//!
//! Pattern: Value Object (Adapter to `MediaRef`) - the NAME of one media object (`ImageObject`); the work holds it through a
//! `MediaRef`, never bytes or a path (R2). Checked once by the released `ObjectName` rules.

use std::fmt;

use fs_kernel_types::variants::{MediaRef, NameProblem, ObjectName};

/// Pattern: Value Object - the name of one image record of this module (`picture.sunset-2026` ...). Two owners holding the same
/// bytes hold two image records with two names.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ImageName(ObjectName);

impl ImageName {
    /// The name `text`.
    ///
    /// # Errors
    /// The broken rule of an object name.
    pub fn parse(text: &str) -> Result<Self, NameProblem> {
        ObjectName::parse(text).map(Self)
    }

    /// The reference a work's `Depiction` holds for this record.
    #[must_use]
    pub fn media_ref(&self) -> MediaRef {
        MediaRef::new(self.0.clone())
    }

    /// The released object name.
    #[must_use]
    pub const fn object_name(&self) -> &ObjectName {
        &self.0
    }
}

impl From<ImageName> for MediaRef {
    fn from(name: ImageName) -> Self {
        Self::new(name.0)
    }
}

impl From<ImageName> for ObjectName {
    fn from(name: ImageName) -> Self {
        name.0
    }
}

impl From<MediaRef> for ImageName {
    /// The record a `MediaRef` names; whether it is an image record is the store's to know.
    fn from(media: MediaRef) -> Self {
        Self(media.name().clone())
    }
}

impl fmt::Display for ImageName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}
