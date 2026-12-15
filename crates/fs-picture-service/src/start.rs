//! What the picture module tells the shell of every module service about its start.
//!
//! Pattern: Factory Method (`DoorStart::doors`) over the one [`build`]: the doors are made from the start value of the shell (its
//! data folder, owner and ports). The wait for the person "me" is the shell's (`serve_late`), not the module's.

use std::io;

use fs_kernel_service_shell::{About, DoorStart, ModuleName, ModuleService};
use fs_objects::TursoStore;
use fs_picture_store::ObjectPictures;
use fs_rpc::{ServerIdentity, Start};

use crate::compose::{NAME, build};
use crate::forms::PROGRAM;
use crate::service::PictureService;

/// The picture module as a service. It has no sample and never starts without its owner.
#[derive(Clone, Copy, Debug, Default)]
pub struct PictureModule;

impl ModuleService for PictureModule {
    fn module(&self) -> ModuleName {
        ModuleName::new(PROGRAM)
    }

    fn identity(&self) -> ServerIdentity {
        ServerIdentity::new(NAME, env!("CARGO_PKG_VERSION"))
    }

    fn about(&self) -> About {
        About(
            "Serves the form source of the module picture (forms rows, single-record; commands picture.list, picture.get, picture.create, picture.update, image.attach, image.remove); the actor is the connection.",
        )
    }
}

impl DoorStart for PictureModule {
    type Doors = PictureService<ObjectPictures<TursoStore>>;

    async fn doors(&self, start: &Start) -> io::Result<Self::Doors> {
        build(start).await
    }
}
