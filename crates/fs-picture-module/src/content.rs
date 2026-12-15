//! A work as the content of its record, and back.
//!
//! Pattern: Memento - the ONE form every store keeps: an AS2-shaped JSON value (`kind`, `license`, and the inline `ImageObject`
//! of the attached image). The rules of reading stand here once, so two stores cannot differ. Primitives live only here, at the
//! outer edge. The work holds the NAME of the image record; the record itself sits inline, never the bytes.

use std::sync::Arc;

use fs_kernel_types::{BasicValue, CheckedName, KindName, Measure, MediaTypeName, Reference};
use serde_json::{Value, json};

use crate::{
    ImageName, ImageRecord, License, NamedLicense, NoLicenseGiven, Picture, PictureCode,
    PictureKinds, PictureName, Refusal,
};

/// The AS2 `context` of every stored work: what a store lists when it lists pictures.
pub const CONTEXT: &str = "picture";
/// The AS2 type of the inline image record.
pub const IMAGE_TYPE: &str = "ImageObject";
/// The media type of the content of a picture record.
pub const MEDIA_TYPE: &str = "application/vnd.freesynergy.picture+json";

/// The content of the record of `picture` with its image record `image` (which must be the one the work names).
#[must_use]
pub fn to_value(picture: &Picture, image: Option<&ImageRecord>) -> Value {
    json!({
        "kind": picture.kind().name().to_string(),
        "license": picture.license().name().map(ToString::to_string),
        "image": image.map(image_value),
    })
}

fn measure_value(measure: Option<&Measure>) -> Value {
    measure.map_or(Value::Null, |m| {
        let (value, unit) = m.to_parts();
        json!({ "value": value, "unit": unit })
    })
}

fn image_value(image: &ImageRecord) -> Value {
    json!({
        "type": IMAGE_TYPE,
        "name": image.name().to_string(),
        "content": image.content().canonical(),
        "encodingFormat": image.encoding_format().as_str(),
        "contentSize": measure_value(image.content_size()),
        "width": measure_value(image.width()),
        "height": measure_value(image.height()),
    })
}

/// The work a record holds, titled `title`; its kind is found through `kinds`.
///
/// # Errors
/// `bad-record`: any part is missing, of the wrong shape, or of a kind nothing is registered for. The refusal says nothing of
/// the content.
pub fn from_value(
    title: &str,
    value: &Value,
    kinds: &PictureKinds,
) -> Result<(Picture, Option<ImageRecord>), Refusal> {
    let bad = || Refusal::new(PictureCode::BadRecord);
    let kind_name = value
        .get("kind")
        .and_then(Value::as_str)
        .and_then(|t| KindName::parse(t).ok())
        .ok_or_else(bad)?;
    let kind = kinds.shared(&kind_name)?;
    let name = PictureName::new(title).map_err(|_| bad())?;
    let license: Arc<dyn License> = match value.get("license") {
        Some(Value::String(text)) => Arc::new(NamedLicense::parse(text).map_err(|_| bad())?),
        Some(Value::Null) => Arc::new(NoLicenseGiven),
        _ => return Err(bad()),
    };
    let image = match value.get("image") {
        Some(Value::Null) => None,
        Some(object) => Some(image_of(object)?),
        None => return Err(bad()),
    };
    let named = image.as_ref().map(|record| record.name().clone());
    Ok((Picture::kept(kind, name, license, named), image))
}

fn measure_of(value: Option<&Value>) -> Result<Option<Measure>, Refusal> {
    let bad = || Refusal::new(PictureCode::BadRecord);
    match value {
        Some(Value::Null) => Ok(None),
        Some(object) => {
            let text = |key: &str| object.get(key).and_then(Value::as_str).ok_or_else(bad);
            Measure::from_parts(text("value")?, text("unit")?)
                .map(Some)
                .map_err(|_| bad())
        }
        None => Err(bad()),
    }
}

fn image_of(value: &Value) -> Result<ImageRecord, Refusal> {
    let bad = || Refusal::new(PictureCode::BadRecord);
    if value.get("type").and_then(Value::as_str) != Some(IMAGE_TYPE) {
        return Err(bad());
    }
    let text = |key: &str| value.get(key).and_then(Value::as_str).ok_or_else(bad);
    Ok(ImageRecord::kept(
        ImageName::parse(text("name")?).map_err(|_| bad())?,
        Reference::parse(text("content")?).map_err(|_| bad())?,
        MediaTypeName::parse(text("encodingFormat")?).map_err(|_| bad())?,
        measure_of(value.get("contentSize"))?,
        measure_of(value.get("width"))?,
        measure_of(value.get("height"))?,
    ))
}
