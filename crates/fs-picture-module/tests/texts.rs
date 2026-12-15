//! The words of the module: both languages have the same keys, and every kind and refusal has its words.
//!
//! Pattern: Specification - each test is one promise of the texts (define once: the words live in `texts/` only).

use std::collections::BTreeSet;

use fs_kernel_types::CheckedName;
use fs_kernel_types::coded::{ErrorCode, message_key};
use fs_picture_module::{Painting, Photograph, PictureCode, PictureKind};

fn keys(language: &str) -> BTreeSet<String> {
    let path = format!("{}/../../texts/{language}.mf2", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path)
        .expect("the texts file")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| l.split_once(" = ").expect("key = value").0.to_owned())
        .collect()
}

#[test]
fn both_languages_have_the_same_keys() {
    assert_eq!(keys("en"), keys("de"));
}

#[test]
fn every_refusal_has_its_words() {
    let en = keys("en");
    for &code in PictureCode::ALL {
        assert!(en.contains(&message_key(code)), "no words for {code:?}");
    }
}

#[test]
fn every_kind_has_the_words_its_sheet_names() {
    let en = keys("en");
    for kind in [&Photograph as &dyn PictureKind, &Painting] {
        let sheet = kind.sheet().expect("a sheet");
        let label = &sheet.own().label;
        assert!(en.contains(label), "no words for {}", sheet.kind().as_str());
    }
    assert!(en.contains("picture.license.none"));
}
