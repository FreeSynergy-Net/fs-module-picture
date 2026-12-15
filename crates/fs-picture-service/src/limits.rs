//! What a person may set about the module: the size of a page, and how long the files are waited for.
//!
//! Pattern: Parameter Object (data with a default) - the default ships as data here and a settings profile replaces it; no number
//! stands in the code of a command. Nothing picks its own profile: the composition root hands the limits in.

use crate::files::FilesWait;

/// How many works a page holds: when the caller names none, and the most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageSize {
    default: u32,
    max: u32,
}

impl PageSize {
    /// A page of `default` works when none is asked, never more than `max` (and never fewer than one).
    #[must_use]
    pub const fn new(default: u32, max: u32) -> Self {
        let max = if max == 0 { 1 } else { max };
        let default = if default == 0 || default > max {
            max
        } else {
            default
        };
        Self { default, max }
    }

    /// The default size: 100, at most 500 (the limit the command `picture.list` declares).
    #[must_use]
    pub const fn standard() -> Self {
        Self::new(100, 500)
    }

    /// How many to give for a caller who asked `asked` (0 = nothing named).
    #[must_use]
    pub fn of(self, asked: u32) -> usize {
        (if asked == 0 {
            self.default
        } else {
            asked.min(self.max)
        }) as usize
    }
}

/// The limits and defaults of the module.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// The page size.
    pub page: PageSize,
    /// How long the files are waited for before an attach says they cannot be reached.
    pub files: FilesWait,
}

impl Limits {
    /// The shipped defaults: 100 works a page, the files waited for five seconds. (Card: the settings profile store replaces them
    /// when it is usable.)
    #[must_use]
    pub fn standard() -> Self {
        Self {
            page: PageSize::standard(),
            files: FilesWait::standard(),
        }
    }
}
