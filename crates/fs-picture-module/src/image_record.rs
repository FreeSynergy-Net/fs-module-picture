//! The record of one image.
//!
//! Pattern: Value Object (a record of the kit `ImageObject`) - every fact of it comes from the stored file, through the port;
//! no caller types a size, a width or a media type.

use fs_kernel_decision::Ruling;
use fs_kernel_storage::{Entry, Kind};
use fs_kernel_types::kit::{MEDIA_KITS, MediaKit};
use fs_kernel_types::{BasicValue, Decimal, Measure, MediaTypeName, Reference, UnitRef};

use crate::{ImageName, PictureCode, Refusal, Verdict};

/// The released media kit of `ImageObject` (the one that admits `image/*`), found by its kit name.
///
/// # Panics
/// Never: the released set of media kits holds `image_object`.
fn image_kit() -> &'static MediaKit {
    MEDIA_KITS
        .iter()
        .find(|media| media.kit().name == "image_object")
        .expect("the released media kits hold `image_object`")
}

/// A size in bytes as a `Measure` in the unit `By` (UCUM). A size no exact decimal holds is a bad record, never a guess.
fn size_in_bytes(size: u64) -> Result<Measure, Refusal> {
    let bytes = i64::try_from(size).map_err(|_| Refusal::new(PictureCode::BadRecord))?;
    let unit = UnitRef::ucum("By").expect("`By` is a valid UCUM code");
    Ok(Measure::new(Decimal::from_i64(bytes), unit))
}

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
        let refused = || Ruling::No(Refusal::new(PictureCode::NotAnImage));
        if entry.kind != Kind::File {
            return refused();
        }
        let (Some(file), Some(media_type)) = (&entry.file_ref, &entry.media_type) else {
            return refused();
        };
        let Ok(encoding_format) = MediaTypeName::parse(&media_type.0) else {
            return refused();
        };
        if image_kit().admits(&encoding_format).is_err() {
            return refused();
        }
        let content_size = match entry.size.map(size_in_bytes).transpose() {
            Ok(size) => size,
            Err(refusal) => return Ruling::No(refusal),
        };
        Ruling::Yes(Self {
            name,
            content: file.iri.clone(),
            encoding_format,
            content_size,
            width: None,
            height: None,
        })
    }

    /// A record read back from a store: its facts were checked when it was made, so they are not asked again.
    #[must_use]
    pub const fn kept(
        name: ImageName,
        content: Reference,
        encoding_format: MediaTypeName,
        content_size: Option<Measure>,
        width: Option<Measure>,
        height: Option<Measure>,
    ) -> Self {
        Self {
            name,
            content,
            encoding_format,
            content_size,
            width,
            height,
        }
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
