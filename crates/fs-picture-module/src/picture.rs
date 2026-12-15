//! A work.
//!
//! Pattern: Aggregate - a work owns its kind, its title, its licence statement and the NAME of its image record; it keeps
//! them valid and tells what is wrong. It never holds bytes or a path (R2).

use std::sync::Arc;

use fs_kernel_types::variants::{Depiction, DuplicateMedium, Medium, ObjectName};

use crate::{ImageName, Licence, NoLicenceGiven, PictureKind, PictureName, Verdict};

/// The medium of the images of a work in slice 1.
const PICTURE_2D: &str = "picture-2d";

/// Pattern: Aggregate - a `Photograph` or a `Painting` (a kind OBJECT, not an enum): title, licence statement and, once
/// attached, the name of its one `picture-2d` image record. Slice 1 holds at most one image per medium.
#[derive(Clone, Debug)]
pub struct Picture {
    kind: Arc<dyn PictureKind>,
    name: PictureName,
    licence: Arc<dyn Licence>,
    image: Option<ImageName>,
}

impl Picture {
    /// A work of `kind` without an image. The licence statement is `NoLicenceGiven` until the caller gives one: there is
    /// never a default open licence.
    #[must_use]
    pub fn new(kind: Arc<dyn PictureKind>, name: PictureName) -> Self {
        Self {
            kind,
            name,
            licence: Arc::new(NoLicenceGiven),
            image: None,
        }
    }

    /// The same work under the licence statement `licence`.
    #[must_use]
    pub fn licensed(mut self, licence: Arc<dyn Licence>) -> Self {
        self.licence = licence;
        self
    }

    /// A work read back from a store: its image name was checked when it was attached, so it is not asked again.
    #[must_use]
    pub fn kept(
        kind: Arc<dyn PictureKind>,
        name: PictureName,
        licence: Arc<dyn Licence>,
        image: Option<ImageName>,
    ) -> Self {
        Self {
            kind,
            name,
            licence,
            image,
        }
    }

    /// The kind object.
    #[must_use]
    pub fn kind(&self) -> &dyn PictureKind {
        &*self.kind
    }

    /// The title.
    #[must_use]
    pub const fn name(&self) -> &PictureName {
        &self.name
    }

    /// The licence statement (`NoLicenceGiven` when none was given).
    #[must_use]
    pub fn licence(&self) -> &dyn Licence {
        &*self.licence
    }

    /// The name of the image record, if one is attached.
    #[must_use]
    pub const fn image(&self) -> Option<&ImageName> {
        self.image.as_ref()
    }

    /// The medium of the images of a work (`picture-2d`).
    ///
    /// # Panics
    /// Never: the word is a valid medium name.
    #[must_use]
    pub fn medium() -> Medium {
        Medium::parse(PICTURE_2D).expect("`picture-2d` is a valid medium name")
    }

    /// Tells the work that `image` is its image. The work answers: yes, or no (`duplicate-image` when it has one already).
    pub fn attach(&mut self, image: ImageName) -> Verdict {
        let _ = image;
        todo!("PI-1b: one image per medium; a second is refused as duplicate-image")
    }

    /// The `Depiction` of this work under `name`: its media, one per medium, each a `MediaRef` (the NAME of the image
    /// record); `None` while no image is attached.
    ///
    /// # Errors
    /// [`DuplicateMedium`]: never in slice 1 (one image per medium); kept so a later second medium cannot be silent.
    pub fn depiction(&self, name: ObjectName) -> Result<Option<Depiction>, DuplicateMedium> {
        let _ = name;
        todo!("PI-1b: Depiction::new(name, [(picture-2d, MediaRef)]) when an image is attached")
    }
}
