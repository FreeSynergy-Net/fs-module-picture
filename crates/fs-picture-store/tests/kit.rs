//! The object store meets the kit of the port `Pictures`, and keeps a work as a plain AS2 object with an inline `ImageObject`.
//!
//! Pattern: Conformance Kit caller + Specification.

use std::sync::Arc;

use fs_kernel_types::{BasicValue, PersonArt, PersonRef, Reference};
use fs_objects::testing::{options, owner};
use fs_objects::{By, Store, TursoStore};
use fs_picture_module::kit::sample_entry;
use fs_picture_module::store_kit::run;
use fs_picture_module::{FakeFiles, Handles};
use fs_picture_module::{ImageName, Photograph, Picture, PictureKinds, PictureName, Pictures};
use fs_picture_store::ObjectPictures;

fn other_person() -> PersonRef {
    PersonRef {
        id: Reference::parse("urn:uuid:01900000-0000-7000-8000-00000000000b").unwrap(),
        art: PersonArt::Person,
        abzug: None,
    }
}

async fn handles() -> Handles<ObjectPictures<TursoStore>> {
    let store = Arc::new(TursoStore::open_with(":memory:", options()).await.unwrap());
    let files_a = Arc::new(FakeFiles::default());
    let files_b = Arc::new(FakeFiles::default());
    let a = ObjectPictures::new(
        Arc::clone(&store),
        By::new("urn:fs:test-a", owner()),
        PictureKinds::standard(),
        files_a.clone(),
    );
    let b = ObjectPictures::new(
        store,
        By::new("urn:fs:test-b", other_person()),
        PictureKinds::standard(),
        files_b.clone(),
    );
    Handles {
        a,
        b,
        files_a,
        files_b,
    }
}

#[tokio::test(flavor = "current_thread")]
async fn the_object_store_meets_the_kit() {
    run(handles).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_work_is_a_plain_as2_object_with_an_inline_image_and_no_bytes() {
    let store = Arc::new(TursoStore::open_with(":memory:", options()).await.unwrap());
    let files = Arc::new(FakeFiles::default());
    let entry = sample_entry(1, 1, Some("image/png"), Some(2048));
    files.put(&entry);
    let pictures = ObjectPictures::new(
        Arc::clone(&store),
        By::new("urn:fs:test-a", owner()),
        PictureKinds::standard(),
        files,
    );
    let made = pictures
        .create(Picture::new(
            Arc::new(Photograph),
            PictureName::new("Lake").unwrap(),
        ))
        .await
        .granted()
        .unwrap();
    pictures
        .attach_image(
            &made.id,
            made.revision,
            ImageName::parse("picture.lake").unwrap(),
            entry.file_ref.clone().unwrap(),
        )
        .await
        .granted()
        .unwrap();
    let raw = store
        .get(made.id.to_string().parse().unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(raw.envelope.object_type, "Photograph");
    assert_eq!(raw.envelope.context.as_deref(), Some("picture"));
    assert_eq!(raw.content["image"]["type"], "ImageObject");
    assert_eq!(raw.content["image"]["encodingFormat"], "image/png");
    assert_eq!(raw.content["image"]["contentSize"]["unit"], "ucum:By");
    let text = raw.content.to_string();
    assert!(!text.contains("sample"), "no file name in the record");
}
