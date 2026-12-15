//! The kinds of work.
//!
//! Pattern: Strategy in a Registry - each kind of work is one object behind `PictureKind`; a new kind (a `Drawing` of raster
//! sort, a `Sketch` ...) is a new object and one `register` call, and no existing file changes. Never an enum with branches.

use std::fmt::Debug;
use std::sync::Arc;

use fs_kernel_registry::{Keyed, Refused, Registry};
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{DescriptionProblem, KindName, KindSheet, TypeDescription};

use crate::{PictureCode, Refusal};

/// Pattern: Strategy - one kind of work: its NAME and its sheet. Both kinds of slice 1 extend `CreativeWork` and add no own
/// field; the images come through the `Depiction`.
pub trait PictureKind: Keyed + Debug + Send + Sync {
    /// The kind NAME (`Photograph`, `Painting`), the same as the released kind name of the sheet.
    fn name(&self) -> KindName;

    /// The sheet of the kind: its own part (none in slice 1) and the parent `CreativeWork`; the type registry resolves it.
    ///
    /// # Errors
    /// The defect of the sheet (a bug of the kind, found by the kit).
    fn sheet(&self) -> Result<KindSheet, DescriptionProblem>;
}

/// Pattern: Strategy (a kind of [`PictureKind`]) - a photograph (schema.org `Photograph`), extends `CreativeWork`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Photograph;

/// Pattern: Strategy (a kind of [`PictureKind`]) - a painting (schema.org `Painting`), extends `CreativeWork`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Painting;

impl Keyed for Photograph {
    fn key(&self) -> &'static str {
        "photograph"
    }
}

impl Keyed for Painting {
    fn key(&self) -> &'static str {
        "painting"
    }
}

impl PictureKind for Photograph {
    fn name(&self) -> KindName {
        KindName::parse("Photograph").expect("`Photograph` is a valid kind name")
    }

    fn sheet(&self) -> Result<KindSheet, DescriptionProblem> {
        sheet_of(
            "Photograph",
            "https://schema.org/Photograph",
            "picture.photograph",
        )
    }
}

impl PictureKind for Painting {
    fn name(&self) -> KindName {
        KindName::parse("Painting").expect("`Painting` is a valid kind name")
    }

    fn sheet(&self) -> Result<KindSheet, DescriptionProblem> {
        sheet_of(
            "Painting",
            "https://schema.org/Painting",
            "picture.painting",
        )
    }
}

/// The sheet of a kind of work: no own field, the parent `CreativeWork` (title, description, language, license come from it).
fn sheet_of(name: &str, standard: &str, label: &str) -> Result<KindSheet, DescriptionProblem> {
    let own = TypeDescription::new(name, "picture", standard, label);
    Ok(KindSheet::new(own)?.extends(KindName::creative_work()))
}

/// Pattern: Registry - the kinds of work by kind name; the composition root fills it. A stored record names its kind, this
/// finds the object.
pub struct PictureKinds {
    kinds: Registry<Shared>,
}

/// A kind object that works can share (the registry holds boxes; a work holds an `Arc`).
struct Shared(Arc<dyn PictureKind>);

impl Keyed for Shared {
    fn key(&self) -> &str {
        self.0.key()
    }
}

impl PictureKinds {
    /// The kinds of this crate (`Photograph`, `Painting`).
    ///
    /// # Panics
    /// Never: the two kind names differ.
    #[must_use]
    pub fn standard() -> Self {
        let mut kinds = Self::new();
        for kind in [
            Box::new(Photograph) as Box<dyn PictureKind>,
            Box::new(Painting),
        ] {
            kinds
                .register(kind)
                .expect("the standard kinds have different names");
        }
        kinds
    }

    /// No kind at all; the composition root adds what it wants.
    #[must_use]
    pub fn new() -> Self {
        Self {
            kinds: Registry::new(),
        }
    }

    /// Adds one more kind.
    ///
    /// # Errors
    /// [`Refused`]: the kind name is in use; nothing changed.
    pub fn register(&mut self, kind: Box<dyn PictureKind>) -> Result<&mut Self, Refused> {
        self.kinds.register(Box::new(Shared(Arc::from(kind))))?;
        Ok(self)
    }
}

impl Default for PictureKinds {
    /// No kind at all, like [`PictureKinds::new`].
    fn default() -> Self {
        Self::new()
    }
}

impl PictureKinds {
    /// The kind a stored record names (the registry key is the lower-case kind name).
    ///
    /// # Errors
    /// `bad-record`: no kind of this name is registered.
    pub fn kind(&self, name: &KindName) -> Result<&dyn PictureKind, Refusal> {
        self.kinds
            .get(&name.as_str().to_ascii_lowercase())
            .map(|shared| &*shared.0)
            .ok_or(Refusal::new(PictureCode::BadRecord))
    }

    /// The same kind object as a handle a work can hold.
    ///
    /// # Errors
    /// `bad-record`: no kind of this name is registered.
    pub fn shared(&self, name: &KindName) -> Result<Arc<dyn PictureKind>, Refusal> {
        self.kinds
            .get(&name.as_str().to_ascii_lowercase())
            .map(|shared| Arc::clone(&shared.0))
            .ok_or(Refusal::new(PictureCode::BadRecord))
    }
}
