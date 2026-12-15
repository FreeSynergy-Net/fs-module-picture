//! `fs-picture-module`: what the module `picture` knows about still pictures: the works `Photograph` and `Painting` (kinds
//! extending `CreativeWork`) and their `ImageObject` records, tied to the work by a `Depiction` of the medium `picture-2d`.
//! A work holds only the NAME of an image record, never bytes or a path. It holds no bytes (storage), no editing step, no
//! capture, no gallery and no licence maths.
//!
//! Interface commit (slice PI-1a): the names, the traits and the types; the bodies that carry a rule are `todo!()` until the
//! traits are reviewed.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
// interface commit, bodies follow in PI-1b
#![allow(clippy::todo, reason = "interface commit, bodies follow in PI-1b")]
#![allow(
    clippy::needless_pass_by_value,
    reason = "interface commit, bodies follow in PI-1b: the arguments are consumed there"
)]

mod image_name;
mod image_record;
#[cfg(feature = "conformance")]
pub mod kit;
mod licence;
mod names;
mod picture;
mod picture_kind;
mod picture_name;
mod pictures;
mod refusal;
mod stat_by_ref;

pub use image_name::ImageName;
pub use image_record::ImageRecord;
pub use licence::{LICENCE_NAME_MAX, Licence, LicenceName, NamedLicence, NoLicenceGiven};
pub use names::PictureId;
pub use picture::Picture;
pub use picture_kind::{Painting, Photograph, PictureKind, PictureKinds};
pub use picture_name::{PICTURE_NAME_MAX, PictureName};
pub use pictures::{Pictures, StoredPicture};
pub use refusal::{PictureCode, Refusal, Verdict};
pub use stat_by_ref::{NotFound, StatByRef};
