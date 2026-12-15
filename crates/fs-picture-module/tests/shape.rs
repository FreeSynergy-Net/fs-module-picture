//! The shape of the interface: the traits are object-safe and thread-safe, the names check their form, every refusal is a
//! reason of its own, and the seam to storage answers a foreign and a missing file alike, and files it cannot ask never as missing.
//!
//! Pattern: Specification - each test is one promise of the interface.

use std::collections::HashMap;

use async_trait::async_trait;
use fs_kernel_decision::{Needed, Pending, ReasonCode, Ruling, Why};
use fs_kernel_license::LicenseName;
use fs_kernel_registry::Keyed;
use fs_kernel_storage::{Entry, EntryId, Kind};
use fs_kernel_types::CheckedName;
use fs_kernel_types::coded::ErrorCode;
use fs_kernel_types::variants::MediaRef;
use fs_kernel_types::{
    BasicValue, FileRef, MediaType, PersonArt, PersonRef, Reference, TypeProblem,
};
use fs_picture_module::{
    ImageName, LICENSE_TEXT_MAX, License, NamedLicense, NoEntry, NoLicenseGiven, Painting,
    Photograph, PictureCode, PictureId, PictureKind, PictureKinds, PictureName, Pictures, Refusal,
    StatByRef, Verdict,
};

fn thread_safe<T: ?Sized + Send + Sync>() {}

fn person(n: &str) -> PersonRef {
    PersonRef {
        id: Reference::parse(&format!("urn:uuid:00000000-0000-4000-8000-00000000000{n}")).unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

fn file(n: u8) -> FileRef {
    FileRef {
        iri: Reference::parse(&format!("https://example.org/files/{n}")).unwrap(),
        sha256: [n; 32],
        media_type: MediaType("image/png".to_owned()),
    }
}

/// A fake storage seam for ONE caller: it knows the files of its owner only.
struct FakeStat {
    caller: PersonRef,
    files: HashMap<[u8; 32], Entry>,
}

#[async_trait]
impl StatByRef for FakeStat {
    async fn stat_by_ref(&self, file: &FileRef) -> Result<Entry, NoEntry> {
        match self.files.get(&file.sha256) {
            Some(entry) if entry.owner == self.caller => Ok(entry.clone()),
            _ => Err(NoEntry::NotFound),
        }
    }
}

fn entry(owner: PersonRef, file: FileRef) -> Entry {
    Entry {
        id: EntryId("e1".to_owned()),
        name: "a.png".to_owned(),
        kind: Kind::File,
        size: Some(10),
        modified: None,
        media_type: Some(file.media_type.clone()),
        file_ref: Some(file),
        owner,
        etag: None,
        link_target: None,
        generator: None,
    }
}

#[test]
fn the_traits_are_object_safe_and_thread_safe() {
    thread_safe::<dyn Pictures>();
    thread_safe::<dyn StatByRef>();
    thread_safe::<dyn PictureKind>();
    thread_safe::<dyn License>();
    let kinds: Vec<Box<dyn PictureKind>> = vec![Box::new(Photograph), Box::new(Painting)];
    let names: Vec<String> = kinds.iter().map(|k| k.name().to_string()).collect();
    assert_eq!(names, ["Photograph", "Painting"]);
}

#[test]
fn the_standard_kinds_have_different_keys() {
    let _ = PictureKinds::standard();
    assert_ne!(Photograph.key(), Painting.key());
}

#[test]
fn names_keep_their_form() {
    assert!(PictureName::new("Sunset at the lake").is_ok());
    assert_eq!(PictureName::new("   "), Err(TypeProblem::Empty));
    assert!(ImageName::parse("picture.sunset-2026").is_ok());
    assert!(ImageName::parse("Sunset").is_err());
    assert!(PictureId::parse("not an id").is_err());
    assert!(NamedLicense::parse("CC-BY-4.0").is_ok());
    assert!(NamedLicense::parse("").is_err());
}

#[test]
fn an_image_name_converts_to_the_released_media_ref() {
    let name = ImageName::parse("picture.sunset-2026").unwrap();
    let media: MediaRef = name.clone().into();
    assert_eq!(media.name().to_string(), "picture.sunset-2026");
    assert_eq!(ImageName::from(media), name);
}

#[test]
fn a_missing_license_is_no_license_given_never_an_open_one() {
    assert!(NoLicenseGiven.name().is_none());
    let named = NamedLicense::new(LicenseName::parse("CC-BY-4.0").unwrap());
    assert_eq!(named.name().unwrap().as_str(), "CC-BY-4.0");
    // Not an SPDX expression, and too long: refused at the edge.
    assert!(NamedLicense::parse("CC-BY OR").is_err());
    assert!(NamedLicense::parse(&"A".repeat(LICENSE_TEXT_MAX + 1)).is_err());
}

#[test]
fn every_refusal_is_a_reason_of_its_own() {
    for &code in PictureCode::ALL {
        let reason = Refusal::new(code).code();
        assert_eq!(reason.as_str(), format!("picture.{}", code.as_str()));
        assert_ne!(reason, ReasonCode::fixed("picture.refused"));
    }
}

#[tokio::test]
async fn a_foreign_and_a_missing_file_answer_alike() {
    let mine = file(1);
    let theirs = file(2);
    let mut files = HashMap::new();
    files.insert(mine.sha256, entry(person("1"), mine.clone()));
    files.insert(theirs.sha256, entry(person("2"), theirs.clone()));
    let stat = FakeStat {
        caller: person("1"),
        files,
    };
    assert!(stat.stat_by_ref(&mine).await.is_ok());
    let foreign = stat.stat_by_ref(&theirs).await;
    let missing = stat.stat_by_ref(&file(3)).await;
    assert_eq!(foreign.unwrap_err(), missing.unwrap_err());
}

#[test]
fn a_missing_file_is_unknown_and_unreachable_files_are_a_not_yet() {
    // Not there (for the caller): the no `unknown-object`, nothing to wait for.
    let missing: Verdict = NoEntry::NotFound.verdict();
    assert!(
        matches!(&missing, Ruling::No(r) if r.picture_code() == PictureCode::UnknownObject),
        "{missing:?}"
    );
    // Cannot be asked: never a no and never `unknown-object`, a not-yet that waits for the files.
    let unreachable: Verdict = NoEntry::Unavailable.verdict();
    let Ruling::NotYet(pending) = &unreachable else {
        panic!("unreachable files must be a not-yet, got {unreachable:?}");
    };
    assert_eq!(
        PictureCode::waited_for(pending),
        Some(PictureCode::FilesUnreachable)
    );
    assert_ne!(NoEntry::NotFound, NoEntry::Unavailable);
}

#[test]
fn every_code_reads_back_from_its_not_yet_and_a_plain_not_yet_is_none() {
    for &code in PictureCode::ALL {
        assert_eq!(PictureCode::waited_for(&code.pending()), Some(code));
    }
    let plain = Pending::missing(Needed::unreadable());
    assert_eq!(PictureCode::waited_for(&plain), None);
}

#[test]
fn unreachable_files_are_a_problem_of_their_own_kind() {
    let refusal = Refusal::new(PictureCode::FilesUnreachable);
    assert_eq!(refusal.kind().key(), "unavailable");
    assert_ne!(
        refusal.kind().key(),
        Refusal::new(PictureCode::UnknownObject).kind().key()
    );
}
