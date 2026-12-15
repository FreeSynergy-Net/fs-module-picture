//! The rows every kind of work and every image record must pass.
//!
//! Pattern: Conformance Kit (Template Method) - one function runs every row for the kinds it is given; the rows say what a
//! `PictureKind`, a `Picture` and an `ImageRecord` promise and nothing about one kind. A crate that adds a kind (a `Sketch` ...)
//! runs them on its own name. Behind the feature `conformance`. The rows that need a store (a foreign and a missing object
//! answer alike, a stale revision changes nothing) come with the store, slice PI-1c.

use std::sync::Arc;

use fs_kernel_decision::Ruling;
use fs_kernel_storage::{Entry, EntryId, Kind};
use fs_kernel_types::variants::ObjectName;
use fs_kernel_types::{
    BaseKinds, BasicValue, CheckedName, FileRef, KindName, MediaType, PersonArt, PersonRef,
    Reference, TypeRegistry,
};

use crate::{
    ImageName, ImageRecord, License, NamedLicense, NoLicenseGiven, Picture, PictureCode,
    PictureKind, PictureKinds, PictureName, Refusal, Verdict,
};

/// The one owner of the sample entries (the owner is the store's business; the records never name it).
fn owner(n: u8) -> PersonRef {
    PersonRef {
        id: Reference::parse(&format!("urn:uuid:00000000-0000-4000-8000-00000000000{n}"))
            .expect("a valid urn"),
        art: PersonArt::Person,
        abzug: None,
    }
}

/// A stored file of `owner` with the facts a storage backend reports.
///
/// # Panics
/// Never for the fixed values used here.
#[must_use]
pub fn sample_entry(owner_n: u8, sha: u8, media_type: Option<&str>, size: Option<u64>) -> Entry {
    let media = media_type.map(|text| MediaType(text.to_owned()));
    let file = FileRef {
        iri: Reference::parse(&format!("https://example.org/files/{sha}")).expect("a valid iri"),
        sha256: [sha; 32],
        media_type: media
            .clone()
            .unwrap_or_else(|| MediaType("application/octet-stream".to_owned())),
    };
    Entry {
        id: EntryId(format!("e{owner_n}{sha}")),
        name: "sample".to_owned(),
        kind: Kind::File,
        size,
        modified: None,
        media_type: media,
        file_ref: Some(file),
        owner: owner(owner_n),
        etag: None,
        link_target: None,
        generator: None,
    }
}

fn image(text: &str) -> ImageName {
    ImageName::parse(text).expect("a valid image name")
}

pub(crate) fn code<T>(verdict: &Verdict<T>) -> Option<PictureCode> {
    match verdict {
        Ruling::No(refusal) => Some(refusal.picture_code()),
        _ => None,
    }
}

/// Runs every row for the kinds in `samples`, which `kinds` must know under their names.
///
/// # Panics
/// A row that a kind does not meet.
pub fn run(kinds: &PictureKinds, samples: &[Arc<dyn PictureKind>]) {
    for kind in samples {
        sheet_extends_creative_work(kinds, &kind.name());
        work_rows(kind);
    }
    unknown_kind_is_bad_record(kinds);
    record_rows();
    unit_rows();
}

fn sheet_extends_creative_work(kinds: &PictureKinds, name: &KindName) {
    let kind = kinds.kind(name).expect("the kind is registered");
    assert_eq!(&kind.name(), name, "the kind answers to its registry name");
    let sheet = kind.sheet().expect("the sheet is well formed");
    assert_eq!(sheet.kind(), name, "the sheet describes this kind");
    assert_eq!(
        sheet.parents(),
        [KindName::creative_work()],
        "a work extends CreativeWork and nothing else"
    );
    let mut registry = TypeRegistry::new();
    registry
        .resolve(vec![sheet], &BaseKinds)
        .expect("the sheet resolves against the base kinds");
    let described = registry.get(name.as_str()).expect("the kind is resolved");
    assert!(
        described.find_field("name").is_some(),
        "the fields of CreativeWork come with the parent"
    );
}

fn work(kind: &Arc<dyn PictureKind>, title: &str) -> Picture {
    Picture::new(Arc::clone(kind), PictureName::new(title).expect("a title"))
}

fn work_rows(kind: &Arc<dyn PictureKind>) {
    let object = ObjectName::parse("picture.kit-work").expect("a name");
    // A work without an image has no depiction.
    let mut picture = work(kind, "Kit work");
    assert!(picture.image().is_none());
    assert_eq!(picture.depiction(object.clone()), Ok(None));
    // An image is attached once; the second one is refused and the first stays.
    assert_eq!(picture.attach(image("picture.kit-a")), Ruling::Yes(()));
    assert_eq!(
        code(&picture.attach(image("picture.kit-b"))),
        Some(PictureCode::DuplicateImage)
    );
    assert_eq!(picture.image(), Some(&image("picture.kit-a")));
    let depiction = picture
        .depiction(object)
        .expect("one medium")
        .expect("an image is attached");
    let media: Vec<_> = depiction.media().map(ToString::to_string).collect();
    assert_eq!(media, [Picture::medium().to_string()]);
    // No license given is `NoLicenseGiven`, never an open one.
    assert!(picture.license().name().is_none());
    // A license that forbids sharing is recorded and never enforced here: the work still takes its image.
    let mut closed = work(kind, "Closed work").licensed(Arc::new(
        NamedLicense::parse("LicenseRef-all-rights-reserved").expect("an SPDX ref"),
    ));
    assert_eq!(
        closed.license().name().map(ToString::to_string).as_deref(),
        Some("LicenseRef-all-rights-reserved")
    );
    assert_eq!(closed.attach(image("picture.kit-c")), Ruling::Yes(()));
    let _: &dyn License = &NoLicenseGiven;
}

fn unknown_kind_is_bad_record(kinds: &PictureKinds) {
    let nobody = KindName::parse("Sculpture").expect("a kind name");
    assert_eq!(
        kinds.kind(&nobody).err(),
        Some(Refusal::new(PictureCode::BadRecord)),
        "a kind nobody registered is a bad record"
    );
}

fn record_rows() {
    let png = sample_entry(1, 1, Some("image/png"), Some(2048));
    let record = ImageRecord::from_entry(image("picture.kit-png"), &png)
        .granted()
        .expect("a png is an image");
    assert_eq!(record.encoding_format().as_str(), "image/png");
    assert_eq!(
        Some(record.content()),
        png.file_ref.as_ref().map(|file| &file.iri),
        "the record points at the stored object, it holds no bytes"
    );
    assert!(record.width().is_none() && record.height().is_none());
    // A vector image is an image.
    let svg = sample_entry(1, 2, Some("image/svg+xml"), Some(10));
    assert!(
        ImageRecord::from_entry(image("picture.kit-svg"), &svg)
            .granted()
            .is_some()
    );
    // Wrong media type, no media type, a folder, no file reference: not an image, all alike.
    let mut folder = sample_entry(1, 3, Some("image/png"), None);
    folder.kind = Kind::Folder;
    let mut no_ref = sample_entry(1, 4, Some("image/png"), Some(1));
    no_ref.file_ref = None;
    for entry in [
        sample_entry(1, 5, Some("text/plain"), Some(5)),
        sample_entry(1, 6, Some("audio/ogg"), Some(5)),
        sample_entry(1, 7, None, Some(5)),
        folder,
        no_ref,
    ] {
        assert_eq!(
            code(&ImageRecord::from_entry(image("picture.kit-bad"), &entry)),
            Some(PictureCode::NotAnImage)
        );
    }
    // Two owners with the same bytes keep two records of two names, each pointing at its own stored object's reference.
    let mine = sample_entry(1, 9, Some("image/png"), Some(7));
    let theirs = sample_entry(2, 9, Some("image/png"), Some(7));
    let a = ImageRecord::from_entry(image("picture.kit-mine"), &mine)
        .granted()
        .expect("an image");
    let b = ImageRecord::from_entry(image("picture.kit-theirs"), &theirs)
        .granted()
        .expect("an image");
    assert_ne!(a, b, "two owners, two image records");
    assert_ne!(a.name(), b.name());
}

fn unit_rows() {
    let entry = sample_entry(1, 1, Some("image/jpeg"), Some(1_048_576));
    let record = ImageRecord::from_entry(image("picture.kit-size"), &entry)
        .granted()
        .expect("an image");
    let size = record.content_size().expect("the storage knew the size");
    assert_eq!(size.unit.to_string(), "ucum:By", "bytes, in the unit By");
    assert_eq!(size.value.mantissa(), 1_048_576);
    // A size unknown to the storage stays unknown; it is never guessed.
    let unknown = sample_entry(1, 2, Some("image/jpeg"), None);
    let record = ImageRecord::from_entry(image("picture.kit-nosize"), &unknown)
        .granted()
        .expect("an image");
    assert!(record.content_size().is_none());
    // A size no exact decimal holds is refused, not clipped.
    let huge = sample_entry(1, 3, Some("image/jpeg"), Some(u64::MAX));
    assert_eq!(
        code(&ImageRecord::from_entry(image("picture.kit-huge"), &huge)),
        Some(PictureCode::BadRecord)
    );
}
