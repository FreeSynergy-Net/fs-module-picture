//! What a work says about its licence.
//!
//! Pattern: Null Object - a work without a licence reading holds `NoLicenceGiven`, an object that says "none"; it is never a
//! default open licence. The licence is a NAME (an SPDX-like expression as text); `fs-kernel-license` parses and decides at
//! share time, this module only keeps the name.

use std::fmt::{self, Debug};

use fs_kernel_types::TypeProblem;

/// The longest licence name, in bytes.
pub const LICENCE_NAME_MAX: usize = 128;

/// Pattern: Value Object - the name of a licence as the person gave it (`CC-BY-4.0`, `all-rights-reserved`): 1 to
/// [`LICENCE_NAME_MAX`] bytes, no control character. Whether it parses and what it allows is `fs-kernel-license`'s to say.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LicenceName(String);

impl LicenceName {
    /// The licence named `text`.
    ///
    /// # Errors
    /// `Empty`, `TooLong`, `Character` (a control character).
    pub fn new(text: &str) -> Result<Self, TypeProblem> {
        if text.trim().is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.len() > LICENCE_NAME_MAX {
            return Err(TypeProblem::TooLong);
        }
        if text.chars().any(char::is_control) {
            return Err(TypeProblem::Character);
        }
        Ok(Self(text.trim().to_owned()))
    }

    /// The name as written, for the edge (show, store).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for LicenceName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Null Object (a Strategy of "what is said about the licence") - the licence statement of a work: a name, or the
/// statement that none was given.
pub trait Licence: Debug + Send + Sync {
    /// The licence name, or `None` for `NoLicenceGiven`.
    fn name(&self) -> Option<&LicenceName>;
}

/// Pattern: Null Object - no licence was given. It grants nothing: whoever shares the work asks `fs-kernel-license`, which has
/// no licence to read and so says no.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoLicenceGiven;

impl Licence for NoLicenceGiven {
    fn name(&self) -> Option<&LicenceName> {
        None
    }
}

/// Pattern: Value Object (a kind of [`Licence`]) - a licence the person named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedLicence(LicenceName);

impl NamedLicence {
    /// The statement "licensed as `name`".
    #[must_use]
    pub const fn new(name: LicenceName) -> Self {
        Self(name)
    }
}

impl Licence for NamedLicence {
    fn name(&self) -> Option<&LicenceName> {
        Some(&self.0)
    }
}
