//! `fs-picture-module`: what the module `picture` knows about still pictures: the works `Photograph` and `Painting` (kinds
//! extending `CreativeWork`) and their `ImageObject` records, tied to the work by a `Depiction` of the medium `picture-2d`.
//! A work holds only the NAME of an image record, never bytes or a path. It holds no bytes (storage), no editing step, no
//! capture, no gallery and no license maths.
//!
//! Slice PI-1a gave the names, the traits and the types; slice PI-1b the bodies (the rules of a work and of an image record,
//! the sheets of the kinds) and the conformance kit. The store and the service follow in PI-1c and PI-1d.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

pub mod content;
#[cfg(feature = "conformance")]
mod fake_files;
mod image_name;
mod image_record;
#[cfg(feature = "conformance")]
pub mod kit;
mod license;
mod names;
mod picture;
mod picture_kind;
mod picture_name;
mod pictures;
mod refusal;
mod stat_by_ref;
#[cfg(feature = "conformance")]
pub mod store_kit;

#[cfg(feature = "conformance")]
pub use fake_files::{FakeFiles, Handles};
pub use image_name::ImageName;
pub use image_record::ImageRecord;
pub use license::{LICENSE_TEXT_MAX, License, NamedLicense, NoLicenseGiven};
pub use names::PictureId;
pub use picture::Picture;
pub use picture_kind::{Painting, Photograph, PictureKind, PictureKinds};
pub use picture_name::{PICTURE_NAME_MAX, PictureName};
pub use pictures::{Pictures, StoredPicture};
pub use refusal::{PictureCode, Refusal, Verdict};
pub use stat_by_ref::{NotFound, StatByRef};
