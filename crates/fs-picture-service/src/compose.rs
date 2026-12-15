//! The ONE way the picture module comes into being: from the start value of the shell.
//!
//! Pattern: Factory Method - the data folder, the owner (ready, never asked for here) and who on a connection is a person come from
//! the composition root; no owner, a data folder that is not private or a store that fails make no module.

use std::io;
use std::sync::Arc;

use fs_kernel_rights::OwnerOnly;
use fs_kernel_types::{BasicValue as _, PersonRef};
use fs_objects::{By, OpenOptions, TursoStore};
use fs_picture_module::{PictureKinds, Pictures};
use fs_picture_store::ObjectPictures;
use fs_rpc::{Ports, Start, prepare_data_dir};

use crate::core::PictureCore;
use crate::files::{FilesNotConnected, FilesWithin};
use crate::limits::Limits;
use crate::service::PictureService;

/// The name in front of every line of the module.
pub(crate) const NAME: &str = "fs-picture-service";

/// The module over its store `objects.db` in [`Start::data`]. Call it inside the `LocalSet` of the program.
///
/// The files seam is [`FilesNotConnected`] (every attach: the files cannot be reached) until the storage contract can look a file up
/// by its reference (card); any seam is asked within the files wait of the limits.
///
/// # Errors
/// The start value has no owner (nothing is made or opened then), the data folder is not private to this user or cannot be made, or
/// the store cannot be opened.
pub async fn build(start: &Start) -> io::Result<PictureService<ObjectPictures<TursoStore>>> {
    let me = start
        .owner()
        .cloned()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the start value has no owner"))?;
    let ports = start.ports()?;
    let file = prepare_data_dir(start.data())?.join("objects.db");
    let store = TursoStore::open_with(&file, OpenOptions::default().with_owner(me.clone()))
        .await
        .map_err(io::Error::other)?;
    let by = By::new(me.id.canonical(), me.clone());
    let limits = Limits::standard();
    let pictures = ObjectPictures::new(
        Arc::new(store),
        by,
        PictureKinds::standard(),
        Arc::new(FilesWithin::new(Arc::new(FilesNotConnected), limits.files)),
    );
    Ok(build_over(pictures, me, ports, limits))
}

/// The module over a store of works (the object store, or any other that meets the kit) behind the door, with the rules of `me`.
#[must_use]
pub fn build_over<P: Pictures + 'static>(
    pictures: P,
    me: PersonRef,
    ports: Ports,
    limits: Limits,
) -> PictureService<P> {
    let core = PictureCore::new(
        pictures,
        PictureKinds::standard(),
        limits,
        Box::new(OwnerOnly::new(me)),
    );
    PictureService::guarding(core, ports, |why| {
        eprintln!("{NAME}: connection dropped, the system did not say who it is: {why:?}");
    })
}
