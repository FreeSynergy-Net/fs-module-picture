//! The name of a work.
//!
//! Pattern: Value Object - a person's own words, kept as written; checked once.

use std::fmt;

use fs_kernel_types::TypeProblem;

/// The longest name of a work, in characters.
pub const PICTURE_NAME_MAX: usize = 120;

/// Pattern: Value Object - the title a person gave a work (untagged text as written, not a system name): 1 to
/// [`PICTURE_NAME_MAX`] characters, no control character.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PictureName(String);

impl PictureName {
    /// The name `text`.
    ///
    /// # Errors
    /// `Empty` (nothing but blanks), `TooLong`, `Character` (a control character).
    pub fn new(text: &str) -> Result<Self, TypeProblem> {
        if text.trim().is_empty() {
            return Err(TypeProblem::Empty);
        }
        if text.chars().count() > PICTURE_NAME_MAX {
            return Err(TypeProblem::TooLong);
        }
        if text.chars().any(char::is_control) {
            return Err(TypeProblem::Character);
        }
        Ok(Self(text.to_owned()))
    }

    /// The text as written, for the edge (show, store).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PictureName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
