//! The text arguments of a command, and the work a call names.
//!
//! Pattern: Parameter Object - the arguments by path, nothing else taken and nothing twice; an unknown or doubled one is a refusal
//! with its field and reason, never dropped. The reason names the field, never the value (a value may be a title or a file).

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use std::collections::BTreeMap;

use fs_kernel_interfaces::module::{Invocation, Refusal, Value, kinds};
use fs_kernel_types::{BasicValue as _, FileRef, MediaType, Reference};
use fs_picture_module::PictureId;

use crate::forms::refuse;

/// The arguments `picture.list` takes.
pub(crate) const LIST_ARGS: [&str; 2] = ["cursor", "limit"];
/// The arguments `picture.get` and `image.remove` take.
pub(crate) const ID_ARGS: [&str; 1] = ["id"];
/// The arguments `picture.create` takes.
pub(crate) const CREATE_ARGS: [&str; 3] = ["name", "kind", "license"];
/// The arguments `picture.update` takes.
pub(crate) const UPDATE_ARGS: [&str; 4] = ["id", "name", "kind", "license"];
/// The arguments `image.attach` takes.
pub(crate) const ATTACH_ARGS: [&str; 5] =
    ["id", "image", "file.iri", "file.sha256", "file.media-type"];

pub(crate) fn bad(field: &str, why: impl std::fmt::Display) -> Refusal {
    refuse(kinds::BAD_ARGUMENTS, format!("{field}: {why}"))
}

/// The text values of exactly the paths in `allowed`; another path, or one that comes twice, is refused with the reason.
pub(crate) fn only(args: &[Value], allowed: &[&str]) -> Result<BTreeMap<String, String>, Refusal> {
    let mut got = BTreeMap::new();
    for a in args {
        if !allowed.contains(&a.path.as_str()) {
            return Err(bad(
                &a.path,
                format!("unknown argument (allowed: {})", allowed.join(", ")),
            ));
        }
        if got.insert(a.path.clone(), a.text.clone()).is_some() {
            return Err(bad(&a.path, "given twice"));
        }
    }
    Ok(got)
}

/// The text of `key`, if it was given and is not blank.
pub(crate) fn given<'a>(got: &'a BTreeMap<String, String>, key: &str) -> Option<&'a str> {
    got.get(key).map(|t| t.trim()).filter(|t| !t.is_empty())
}

/// The work a call names: `record` or the argument `id` (the same one; a `urn:uuid:` in front does not count).
///
/// # Errors
/// Both name different works, none is named, or the text is no id.
pub(crate) fn target(c: &Invocation, id: Option<&String>) -> Result<PictureId, Refusal> {
    let given = |t: Option<&str>| {
        t.map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
    };
    let one = match (given(c.record.as_deref()), given(id.map(String::as_str))) {
        (Some(r), Some(a))
            if r.trim_start_matches("urn:uuid:") != a.trim_start_matches("urn:uuid:") =>
        {
            return Err(bad("id", "`record` and `id` name different works"));
        }
        (Some(t), _) | (None, Some(t)) => t,
        (None, None) => return Err(bad("id", "is missing (or the record)")),
    };
    PictureId::parse(&one).map_err(|_| bad("id", "is no id of a work"))
}

/// The stored file the three `file.*` arguments name (the hash as 64 hex digits). Nothing about the file is read here: the store
/// asks the files for its facts.
///
/// # Errors
/// A part is missing or is no iri, no hash or no media type.
pub(crate) fn file_of(got: &BTreeMap<String, String>) -> Result<FileRef, Refusal> {
    let need = |key: &str| given(got, key).ok_or_else(|| bad(key, "is missing"));
    let iri = Reference::parse(need("file.iri")?).map_err(|_| bad("file.iri", "is no iri"))?;
    let media = need("file.media-type")?;
    if !media.contains('/') {
        return Err(bad("file.media-type", "is no media type"));
    }
    Ok(FileRef {
        iri,
        sha256: sha256_of(need("file.sha256")?)?,
        media_type: MediaType(media.to_owned()),
    })
}

fn sha256_of(text: &str) -> Result<[u8; 32], Refusal> {
    let wrong = || bad("file.sha256", "is 64 hex digits");
    let digits = text.as_bytes();
    if digits.len() != 64 {
        return Err(wrong());
    }
    let mut out = [0_u8; 32];
    for (byte, pair) in out.iter_mut().zip(digits.chunks(2)) {
        let pair = std::str::from_utf8(pair).map_err(|_| wrong())?;
        *byte = u8::from_str_radix(pair, 16).map_err(|_| wrong())?;
    }
    Ok(out)
}
