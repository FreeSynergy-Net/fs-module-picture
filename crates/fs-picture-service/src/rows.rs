//! A work as a record of the form `rows` or `single-record`.
//!
//! Pattern: Adapter (Projection) - the work of the port as a `RecordView` by the field names of `catalog/forms.json`; the module
//! delivers the values as text, the revision as the token of the contract, and lists what it offers on the record.

use fs_kernel_interfaces::module::{RecordView, Value};
use fs_picture_module::StoredPicture;

use crate::forms::{COMMAND_IMAGE_ATTACH, COMMAND_IMAGE_REMOVE, COMMAND_UPDATE};
use crate::revision::token_of;

fn value(path: &str, text: &str) -> Value {
    Value::new(path, text)
}

fn license_text(stored: &StoredPicture) -> String {
    stored
        .picture
        .license()
        .name()
        .map(ToString::to_string)
        .unwrap_or_default()
}

fn shell(stored: &StoredPicture, values: Vec<Value>, may: &[&str]) -> RecordView {
    let mut view = RecordView::default();
    stored.id.to_string().clone_into(&mut view.id);
    view.values = values;
    view.revision = token_of(stored.revision);
    view.may = may.iter().map(|m| (*m).to_owned()).collect();
    view
}

/// The line of a work in the list: title, kind, license and when it changed.
pub(crate) fn row(stored: &StoredPicture) -> RecordView {
    shell(
        stored,
        vec![
            value("name", stored.picture.name().as_str()),
            value("kind", &stored.picture.kind().name().to_string()),
            value("license", &license_text(stored)),
            value("updated", &stored.updated.to_rfc3339().unwrap_or_default()),
        ],
        &[COMMAND_UPDATE],
    )
}

/// The whole work: title, kind, license and the name of its image record (empty when none). It offers the image command that
/// fits: attach while there is no image, remove while there is one.
pub(crate) fn whole(stored: &StoredPicture) -> RecordView {
    let picture = &stored.picture;
    let image = picture.image().map(ToString::to_string).unwrap_or_default();
    let image_command = if picture.image().is_some() {
        COMMAND_IMAGE_REMOVE
    } else {
        COMMAND_IMAGE_ATTACH
    };
    shell(
        stored,
        vec![
            value("name", picture.name().as_str()),
            value("kind", &picture.kind().name().to_string()),
            value("license", &license_text(stored)),
            value("image", &image),
        ],
        &[COMMAND_UPDATE, image_command],
    )
}
