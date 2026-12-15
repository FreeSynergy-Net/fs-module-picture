//! The rows every store of pictures must pass.
//!
//! Pattern: Conformance Kit (Template Method) - one function runs every row for the store it is given; the rows say what the
//! port `Pictures` promises and nothing about one store. Behind the feature `conformance`. Stub in the interface commit: the
//! rows are written in PI-1b (hostile rows: wrong media type, a work without an image, two owners with the same bytes are two
//! objects, foreign and missing answer alike, a stale revision changes nothing).

use crate::{Pictures, StatByRef};

/// Runs every row against `store`, whose files `stat` answers for.
///
/// # Panics
/// A row that the store does not meet.
pub async fn run(store: &dyn Pictures, stat: &dyn StatByRef) {
    let _ = (store, stat);
    todo!("PI-1b: the rows")
}
