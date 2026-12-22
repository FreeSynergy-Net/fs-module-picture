//! The catalog the crate carries is the sheet's catalog: it names the module and the kind `Picture` (extends `ImageObject`).
//!
//! Pattern: Specification (tests).
use serde_json::Value;

fn catalog() -> Value {
    serde_json::from_str(fs_picture::CATALOG).expect("the catalog is JSON")
}

#[test]
fn the_catalog_names_the_module_and_the_picture_kind() {
    let c = catalog();
    assert_eq!(c["module"], "picture");
    let kinds: Vec<&str> = c["kinds"]
        .as_array()
        .expect("kinds")
        .iter()
        .map(|k| k["kind"].as_str().expect("kind"))
        .collect();
    assert_eq!(kinds, ["pictures"]);
}

#[test]
fn picture_extends_image_object_and_nothing_else() {
    assert_eq!(
        catalog()["kinds"][0]["extends"],
        serde_json::json!(["ImageObject"])
    );
}

#[test]
fn the_capture_claim_is_not_a_field_yet() {
    let c = catalog();
    let fields = c["kinds"][0]["fields"].to_string();
    assert!(
        !fields.contains("capture"),
        "the claim must be stamped by the host, so it is not a field"
    );
}

#[test]
fn delete_is_the_persons_act_and_needs_the_revision() {
    let c = catalog();
    let words = c["kinds"][0]["words"].as_array().expect("words");
    let delete = words
        .iter()
        .find(|w| w["word"] == "delete")
        .expect("delete");
    assert_eq!(delete["human_only"], true);
    assert_eq!(delete["expect"], "required");
}

#[test]
fn the_crate_copy_is_the_generated_catalog() {
    let generated = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../sheet/catalog/commands.json"
    ))
    .expect("the generated catalog");
    assert_eq!(
        fs_picture::CATALOG,
        generated,
        "run `fs-blueprint commands sheet --pkg-version 0.1.0` and copy sheet/catalog/commands.json to crates/fs-picture/data/"
    );
}
