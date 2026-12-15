//! Runs the conformance kit on the kinds of this crate.
//!
//! Pattern: Specification - the kit is the contract; this file only hands it the standard kinds.

use std::sync::Arc;

use fs_picture_module::kit;
use fs_picture_module::{Painting, Photograph, PictureKind, PictureKinds};

#[test]
fn the_standard_kinds_meet_every_row() {
    let samples: Vec<Arc<dyn PictureKind>> = vec![Arc::new(Photograph), Arc::new(Painting)];
    kit::run(&PictureKinds::standard(), &samples);
}

#[test]
fn a_kit_run_with_no_kind_still_checks_records_and_units() {
    kit::run(&PictureKinds::new(), &[]);
}
