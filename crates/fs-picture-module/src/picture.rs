//! A work.
//!
//! Pattern: Aggregate - a work owns its kind, its title, its license statement and the NAME of its image record; it keeps
//! them valid and tells what is wrong. It never holds bytes or a path (R2).

use std::sync::Arc;

use fs_kernel_types::variants::{Depiction, DuplicateMedium, Medium, ObjectName};

use fs_kernel_decision::Ruling;

use crate::{
    ImageName, License, NoLicenseGiven, PictureCode, PictureKind, PictureName, Refusal, Verdict,
};

/// The medium of the images of a work in slice 1.
const PICTURE_2D: &str = "picture-2d";

/// Pattern: Aggregate - a `Photograph` or a `Painting` (a kind OBJECT, not an enum): title, license statement and, once
/// attached, the name of its one `picture-2d` image record. Slice 1 holds at most one image per medium.
#[derive(Clone, Debug)]
pub struct Picture {
    kind: Arc<dyn PictureKind>,
    name: PictureName,
    license: Arc<dyn License>,
    image: Option<ImageName>,
}

impl Picture {
    /// A work of `kind` without an image. The license statement is `NoLicenseGiven` until the caller gives one: there is
    /// never a default open license.
    #[must_use]
    pub fn new(kind: Arc<dyn PictureKind>, name: PictureName) -> Self {
        Self {
            kind,
            name,
            license: Arc::new(NoLicenseGiven),
            image: None,
        }
    }

    /// The same work under the license statement `license`.
    #[must_use]
    pub fn licensed(mut self, license: Arc<dyn License>) -> Self {
        self.license = license;
        self
    }

    /// A work read back from a store: its image name was checked when it was attached, so it is not asked again.
    #[must_use]
    pub fn kept(
        kind: Arc<dyn PictureKind>,
        name: PictureName,
        license: Arc<dyn License>,
        image: Option<ImageName>,
    ) -> Self {
        Self {
            kind,
            name,
            license,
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

    /// The license statement (`NoLicenseGiven` when none was given).
    #[must_use]
    pub fn license(&self) -> &dyn License {
        &*self.license
    }

    /// The license statement as a handle a copy of the work can hold (a replace keeps the caller's statement).
    #[must_use]
    pub fn license_handle(&self) -> Arc<dyn License> {
        Arc::clone(&self.license)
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
        if self.image.is_some() {
            return Ruling::No(Refusal::new(PictureCode::DuplicateImage));
        }
        self.image = Some(image);
        Ruling::Yes(())
    }

    /// Takes the image away from the work and gives its name back (`None` when it had none). The bytes are not touched: they
    /// are in the storage, and the work only stops naming them.
    pub fn detach(&mut self) -> Option<ImageName> {
        self.image.take()
    }

    /// The `Depiction` of this work under `name`: its media, one per medium, each a `MediaRef` (the NAME of the image
    /// record); `None` while no image is attached.
    ///
    /// # Errors
    /// [`DuplicateMedium`]: never in slice 1 (one image per medium); kept so a later second medium cannot be silent.
    pub fn depiction(&self, name: ObjectName) -> Result<Option<Depiction>, DuplicateMedium> {
        self.image
            .as_ref()
            .map(|image| Depiction::new(name, vec![(Self::medium(), image.media_ref())]))
            .transpose()
    }
}
