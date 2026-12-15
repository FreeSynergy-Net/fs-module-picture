//! What a work says about its license.
//!
//! Pattern: Null Object - a work without a license reading holds `NoLicenseGiven`, an object that says "none"; it is never a
//! default open license. The license is a `LicenseName` of `fs-kernel-license` (an SPDX expression, parsed once at the edge);
//! that crate decides at share time what it allows, this module only keeps the name.

use std::fmt::Debug;

use fs_kernel_license::{LicenseName, LicenseProblem};

/// The longest license text a work keeps, in bytes (a floor against a huge stored expression; real SPDX texts are far shorter).
pub const LICENSE_TEXT_MAX: usize = 256;

/// Pattern: Null Object (a Strategy of "what is said about the license") - the license statement of a work: a name, or the
/// statement that none was given.
pub trait License: Debug + Send + Sync {
    /// The license name, or `None` for `NoLicenseGiven`.
    fn name(&self) -> Option<&LicenseName>;
}

/// Pattern: Null Object - no license was given. It grants nothing: whoever shares the work asks `fs-kernel-license`, which has
/// no license to read and so says no. Recorded, never enforced here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoLicenseGiven;

impl License for NoLicenseGiven {
    fn name(&self) -> Option<&LicenseName> {
        None
    }
}

/// Pattern: Value Object (a kind of [`License`]) - a license the person named, as an SPDX expression. A license that refuses
/// `Distribute` is kept like any other: this module records, the door of the sharing module decides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedLicense(LicenseName);

impl NamedLicense {
    /// The statement "licensed as `name`".
    #[must_use]
    pub const fn new(name: LicenseName) -> Self {
        Self(name)
    }

    /// The statement read from the SPDX text `text` (at the outer edge, once).
    ///
    /// # Errors
    /// `Empty`; `Syntax` (not an SPDX expression, or longer than [`LICENSE_TEXT_MAX`] bytes: the span names the excess).
    pub fn parse(text: &str) -> Result<Self, LicenseProblem> {
        if text.len() > LICENSE_TEXT_MAX {
            return Err(LicenseProblem::Syntax {
                from: LICENSE_TEXT_MAX,
                to: text.len(),
            });
        }
        LicenseName::parse(text).map(Self)
    }
}

impl License for NamedLicense {
    fn name(&self) -> Option<&LicenseName> {
        Some(&self.0)
    }
}
