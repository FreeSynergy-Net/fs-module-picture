//! `fs-picture-service`: the module picture as a service (one process per person) over fs-rpc. It serves the form source of the
//! module `picture` as `Guarded<PictureCore<P>>` (rights: the owner only): the forms `rows@1.0.0` (the list of the person's own
//! works) and `single-record@1.2.0` (one work with the name of its image) and the commands `picture.list`, `picture.get`,
//! `picture.create`, `picture.update`, `image.attach` and `image.remove`. The works are the port `Pictures`, here `ObjectPictures`
//! of `fs-picture-store` over the object model.
//!
//! Nobody names the actor: the connection only decides who may call, the owner is the person "me" of the module person (the service
//! stays up and says `not-set-up-yet` until it exists). Nothing is deleted and nothing is taken back yet. The files module is not
//! connected yet (`FilesNotConnected`): `image.attach` answers `unavailable` (`files-unreachable`) until it is, never "not there".
//! A refusal is a code and nothing else.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod args;
mod catalog;
mod commands;
mod compose;
mod core;
mod errors;
mod files;
mod forms;
mod limits;
mod revision;
mod rows;
mod service;
mod start;

pub use catalog::{COMMANDS, FORMS};
pub use compose::{build, build_over};
pub use core::PictureCore;
pub use files::{FilesNotConnected, FilesWait, FilesWithin};
pub use forms::{
    COMMAND_CREATE, COMMAND_GET, COMMAND_IMAGE_ATTACH, COMMAND_IMAGE_REMOVE, COMMAND_LIST,
    COMMAND_UPDATE, FORM_RECORD, FORM_ROWS, LEVEL, PROGRAM, PROVIDER,
};
pub use limits::{Limits, PageSize};
pub use service::PictureService;
pub use start::PictureModule;
