//! The six commands of the module: `picture.list`, `picture.get`, `picture.create`, `picture.update`, `image.attach`, `image.remove`.
//!
//! Pattern: Command (one method per command over the port `Pictures`) - the text values of the wire checked into the values of the
//! module once (`PictureName`, `NamedLicense`, `FileRef`, a kind by the registry of kinds), a no of the port as a `Refusal` of codes.
//! The actor is the connection, never an argument; whether the caller may is asked by `Guarded` (the rules of the owner) before
//! `apply`. A work of someone else and an unknown id are one answer: the store says `unknown-object` for both.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use std::sync::Arc;

use fs_kernel_interfaces::module::{Applied, Invocation, Refusal, kinds};
use fs_kernel_types::{CheckedName as _, KindName, PageCursor, Revision};
use fs_picture_module::{
    ImageName, NamedLicense, Picture, PictureKind, PictureName, Pictures, StoredPicture,
};

use crate::args::{
    ATTACH_ARGS, CREATE_ARGS, ID_ARGS, LIST_ARGS, UPDATE_ARGS, bad, file_of, given, only, target,
};
use crate::core::PictureCore;
use crate::errors::through;
use crate::forms::refuse;
use crate::revision::revision_of;

fn done(record: &str, text: &str) -> Applied {
    let mut done = Applied::default();
    record.clone_into(&mut done.record);
    text.clone_into(&mut done.text);
    done
}

fn set_only(c: &Invocation) -> Result<(), Refusal> {
    if c.record.as_deref().is_some_and(|r| !r.is_empty()) {
        return Err(bad(&c.command, "is about the set: `record` must be empty"));
    }
    Ok(())
}

fn no_expect(c: &Invocation) -> Result<(), Refusal> {
    if c.expect.is_some() {
        return Err(refuse(
            kinds::UNSUPPORTED,
            format!(
                "{} has no compare-and-set: `expect` is not taken",
                c.command
            ),
        ));
    }
    Ok(())
}

/// The revision the caller saw, from `expect`.
fn seen(c: &Invocation) -> Result<Revision, Refusal> {
    c.expected_revision()
        .as_ref()
        .and_then(revision_of)
        .ok_or_else(|| {
            refuse(
                kinds::BAD_ARGUMENTS,
                format!(
                    "{} needs the revision the caller saw in `expect`",
                    c.command
                ),
            )
        })
}

fn license_of(text: &str) -> Result<Arc<NamedLicense>, Refusal> {
    NamedLicense::parse(text)
        .map(Arc::new)
        .map_err(|_| bad("license", "is no SPDX license expression"))
}

fn name_of(text: &str) -> Result<PictureName, Refusal> {
    PictureName::new(text.trim())
        .map_err(|_| bad("name", "is empty, too long or has a control character"))
}

impl<P: Pictures + 'static> PictureCore<P> {
    /// The kind a text names: `photograph` and `Photograph` are the same kind.
    fn kind_of(&self, text: &str) -> Result<Arc<dyn PictureKind>, Refusal> {
        let mut chars = text.trim().chars();
        let spelled: String = chars
            .next()
            .map(|first| {
                first.to_ascii_uppercase().to_string() + &chars.as_str().to_ascii_lowercase()
            })
            .unwrap_or_default();
        KindName::parse(&spelled)
            .ok()
            .and_then(|name| self.kinds.shared(&name).ok())
            .ok_or_else(|| bad("kind", "is no kind of picture"))
    }

    pub(crate) async fn list(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &LIST_ARGS)?;
        no_expect(c)?;
        let after = match given(&got, "cursor") {
            None => None,
            Some(t) if t.parse::<usize>().is_ok() => Some(PageCursor(t.to_owned())),
            Some(_) => return Err(bad("cursor", "is the cursor of a page before")),
        };
        let asked = match given(&got, "limit") {
            None => 0,
            Some(l) => l.parse::<u32>().map_err(|_| bad("limit", "is a number"))?,
        };
        let page = through(self.pictures.list(after, self.limits.page.of(asked)).await)?;
        let more = page.next.is_some();
        Ok(done(
            &page.next.map(|n| n.0).unwrap_or_default(),
            &format!(
                "picture-list:{}{}",
                page.items.len(),
                if more { ":more" } else { "" }
            ),
        ))
    }

    pub(crate) async fn get(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &ID_ARGS[..])?;
        no_expect(c)?;
        let id = target(c, got.get("id"))?;
        let found = through(self.pictures.get(&id).await)?;
        Ok(done(&found.id.to_string(), "picture-found"))
    }

    pub(crate) async fn create(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &CREATE_ARGS)?;
        set_only(c)?;
        no_expect(c)?;
        let name = name_of(given(&got, "name").unwrap_or(""))?;
        let kind = self.kind_of(given(&got, "kind").ok_or_else(|| bad("kind", "is missing"))?)?;
        let mut picture = Picture::new(kind, name);
        if let Some(text) = given(&got, "license") {
            picture = picture.licensed(license_of(text)?);
        }
        let made = through(self.pictures.create(picture).await)?;
        Ok(done(&made.id.to_string(), "picture-created"))
    }

    pub(crate) async fn update(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &UPDATE_ARGS)?;
        let id = target(c, got.get("id"))?;
        let seen = seen(c)?;
        let old: StoredPicture = through(self.pictures.get(&id).await)?;
        let name = match given(&got, "name") {
            Some(text) => name_of(text)?,
            None => old.picture.name().clone(),
        };
        let kind = match given(&got, "kind") {
            Some(text) => self.kind_of(text)?,
            None => self
                .kinds
                .shared(&old.picture.kind().name())
                .map_err(|_| refuse(kinds::INTERNAL, "bad-record"))?,
        };
        let license: Arc<dyn fs_picture_module::License> = match given(&got, "license") {
            Some(text) => license_of(text)?,
            None => old.picture.license_handle(),
        };
        let picture = Picture::kept(kind, name, license, old.picture.image().cloned());
        let kept = through(self.pictures.replace(&id, seen, picture).await)?;
        Ok(done(&kept.id.to_string(), "picture-updated"))
    }

    pub(crate) async fn image_attach(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &ATTACH_ARGS)?;
        let id = target(c, got.get("id"))?;
        let seen = seen(c)?;
        let image =
            ImageName::parse(given(&got, "image").ok_or_else(|| bad("image", "is missing"))?)
                .map_err(|_| bad("image", "is no name of an image record"))?;
        let file = file_of(&got)?;
        let kept = through(self.pictures.attach_image(&id, seen, image, file).await)?;
        Ok(done(&kept.id.to_string(), "image-attached"))
    }

    pub(crate) async fn image_remove(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = only(&c.args, &ID_ARGS[..])?;
        let id = target(c, got.get("id"))?;
        let seen = seen(c)?;
        let kept = through(self.pictures.detach_image(&id, seen).await)?;
        Ok(done(&kept.id.to_string(), "image-removed"))
    }
}
