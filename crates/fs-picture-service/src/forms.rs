//! What the module says about itself, and the refusals it speaks.
//!
//! Pattern: Adapter - the names of `catalog/forms.json` and `catalog/commands.json` as constants, and the `Refusal` of the module
//! contract (`fs_kernel_interfaces::module`) as one function; the wrapper adds the prefix `form-source-`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::forms::parse_key;
use fs_kernel_interfaces::module::{NamedKind, Refusal};

/// Who the service says it is in `hello`: the module name and the contract.
pub const PROVIDER: &str = "picture";
/// The module name of the socket and the data folder (`picture.sock`).
pub const PROGRAM: &str = "picture";
/// The level of `FormSource` this core says: 1 = page and invoke (nothing is logged for taking back yet).
pub const LEVEL: u32 = 1;
/// The list of works; `catalog/forms.json` declares it as `1.0.0`.
pub const FORM_ROWS: &str = "rows@1.0.0";
/// One work as a whole (scope = its id); declared as `1.2.0`.
pub const FORM_RECORD: &str = "single-record@1.2.0";
/// `picture.list`: the caller's own works, a page.
pub const COMMAND_LIST: &str = "picture.list";
/// `picture.get`: one work by id (read).
pub const COMMAND_GET: &str = "picture.get";
/// `picture.create`: a new work without an image.
pub const COMMAND_CREATE: &str = "picture.create";
/// `picture.update`: title, kind or license of a work (with the revision it was read at).
pub const COMMAND_UPDATE: &str = "picture.update";
/// `image.attach`: a stored file of the caller as the image of a work.
pub const COMMAND_IMAGE_ATTACH: &str = "image.attach";
/// `image.remove`: the image away from a work (the bytes stay stored).
pub const COMMAND_IMAGE_REMOVE: &str = "image.remove";

/// Which of its forms a key names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Served {
    /// `rows@1.0`: the list.
    Rows,
    /// `single-record@1.2`: one work.
    Record,
}

/// The form a key `name@x.y` or `name@x.y.z` names (the patch does not count), if this module draws it.
pub(crate) fn served(form: &str) -> Option<Served> {
    let (name, v) = parse_key(form)?;
    match (name, v.major, v.minor) {
        ("rows", 1, 0) => Some(Served::Rows),
        ("single-record", 1, 2) => Some(Served::Record),
        _ => None,
    }
}

/// A refusal of `kind` with a reason for people (the status is the kind's).
pub(crate) fn refuse(kind: &'static NamedKind, detail: impl AsRef<str>) -> Refusal {
    Refusal::saying(&kind, detail.as_ref())
}
