//! The stored form of a work: it reads back what it wrote, and a damaged record is `bad-record` and nothing else.
//!
//! Pattern: Specification - each test is one promise of the record form.

use std::sync::Arc;

use fs_picture_module::content::{from_value, to_value};
use fs_picture_module::kit::sample_entry;
use fs_picture_module::{
    ImageName, ImageRecord, NamedLicense, Painting, Picture, PictureCode, PictureKinds, PictureName,
};
use serde_json::json;

fn painting() -> Picture {
    Picture::new(Arc::new(Painting), PictureName::new("Oil").unwrap())
        .licensed(Arc::new(NamedLicense::parse("CC0-1.0").unwrap()))
}

#[test]
fn a_work_with_an_image_reads_back_as_written() {
    let name = ImageName::parse("picture.oil").unwrap();
    let record = ImageRecord::from_entry(
        name.clone(),
        &sample_entry(1, 1, Some("image/png"), Some(77)),
    )
    .granted()
    .unwrap();
    let mut work = painting();
    assert!(work.attach(name).granted().is_some());
    let value = to_value(&work, Some(&record));
    let (back, image) = from_value("Oil", &value, &PictureKinds::standard()).unwrap();
    assert_eq!(image, Some(record));
    assert_eq!(back.image(), work.image());
    assert_eq!(back.kind().name(), work.kind().name());
    assert_eq!(
        back.license().name().map(ToString::to_string).as_deref(),
        Some("CC0-1.0")
    );
}

#[test]
fn a_damaged_record_is_a_bad_record_and_says_nothing_of_its_content() {
    let kinds = PictureKinds::standard();
    let good = to_value(&painting(), None);
    let mut cases = vec![
        json!({}),
        json!(null),
        json!({"kind": "Sculpture", "license": null, "image": null}),
    ];
    for field in ["kind", "license", "image"] {
        let mut broken = good.clone();
        broken.as_object_mut().unwrap().remove(field);
        cases.push(broken);
    }
    let mut wrong_image = good.clone();
    wrong_image["image"] = json!({"type": "Note", "secret": "do not leak"});
    cases.push(wrong_image);
    let mut bad_license = good;
    bad_license["license"] = json!("not a license at all (");
    cases.push(bad_license);
    for case in cases {
        let refusal = from_value("Oil", &case, &kinds).unwrap_err();
        assert_eq!(refusal.picture_code(), PictureCode::BadRecord);
        assert!(!format!("{refusal:?}").contains("leak"));
    }
}
