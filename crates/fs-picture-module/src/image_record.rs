//! The record of one image.
//!
//! Pattern: Value Object (a record of the kit `ImageObject`) - every fact of it comes from the stored file, through the port;
//! no caller types a size, a width or a media type.

use fs_kernel_storage::Entry;
use fs_kernel_types::{Measure, MediaTypeName, Reference};

use crate::{ImageName, Verdict};

/// Pattern: Value Object - an `ImageObject` as this module keeps it: its name, the `content` reference to the storage object
/// (the one that holds the bytes), `encodingFormat` (an `image/*` media type), `contentSize` in bytes and, where a format
/// reading exists, width and height in pixels. Built ONLY by [`ImageRecord::from_entry`]; the caller never types a fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageRecord {
    name: ImageName,
    content: Reference,
    encoding_format: MediaTypeName,
    content_size: Option<Measure>,
    width: Option<Measure>,
    height: Option<Measure>,
}

impl ImageRecord {
    /// The record of the stored file `entry` under `name`. The media type must pass the released `MediaKit` of `ImageObject`
    /// (`image/*`, also `image/svg+xml`); the size comes from the entry in the unit `By`; width and height stay `None` until a
    /// format reading exists (card).
    ///
    /// Tell, don't ask: the answer is yes (with the record), or no with `not-an-image` (no media type, or another family).
    pub fn from_entry(name: ImageName, entry: &Entry) -> Verdict<Self> {
        let _ = (name, entry);
        todo!("PI-1b: media type through MediaKit::admits, size as a Measure in By")
    }

    /// The name of the record.
    #[must_use]
    pub const fn name(&self) -> &ImageName {
        &self.name
    }

    /// The reference to the storage object that holds the bytes.
    #[must_use]
    pub const fn content(&self) -> &Reference {
        &self.content
    }

    /// The media type of the bytes (`image/*`).
    #[must_use]
    pub const fn encoding_format(&self) -> &MediaTypeName {
        &self.encoding_format
    }

    /// The size of the bytes, in `By`, if the storage knew it.
    #[must_use]
    pub const fn content_size(&self) -> Option<&Measure> {
        self.content_size.as_ref()
    }

    /// The width in pixels, if a format reading gave it.
    #[must_use]
    pub const fn width(&self) -> Option<&Measure> {
        self.width.as_ref()
    }

    /// The height in pixels, if a format reading gave it.
    #[must_use]
    pub const fn height(&self) -> Option<&Measure> {
        self.height.as_ref()
    }
}
