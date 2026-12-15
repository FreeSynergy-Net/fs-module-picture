//! `fs-picture-store`: the pictures of the module picture on the object model. Its ONE responsibility: the port `Pictures` over
//! `fs-objects`, so a work is an AS2 object of the type `Photograph` or `Painting` (the context `picture`) whose image record is
//! an inline `ImageObject`, and every change is one unit with its entry in the log.
//!
//! The revision of a work is the `rev` of its object (the port's `Revision` is the revision type of the object model, no second
//! one); a stale write is the `Conflict` of the store's compare-and-set. A store acts for ONE person: it lists and opens only the
//! objects that person owns, and another person's work answers like an unknown id. There is no delete here (it comes as the AS2
//! `Delete` of the log with the trash). The bytes of an image are never here: the work names a stored file.
//!
//! Not here: the rules of a work and of an image record (`fs-picture-module`), the wire and the forms (`fs-picture-service`).
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod object_pictures;
mod stop;

pub use object_pictures::ObjectPictures;
