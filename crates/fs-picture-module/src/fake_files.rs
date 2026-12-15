//! The seam to the files of one person, for the rows of the store kit.
//!
//! Pattern: Fake (test double) - knows exactly the files put into it, like the real seam which answers a file of someone else as
//! not found. Behind the feature `conformance`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use fs_kernel_storage::Entry;
use fs_kernel_types::FileRef;

use crate::{NotFound, StatByRef};

/// The seam to the files of ONE person, for the rows: it knows exactly the files put into it, like the real seam which answers
/// a file of someone else as not found.
#[derive(Default)]
pub struct FakeFiles(Mutex<HashMap<[u8; 32], Entry>>);

impl FakeFiles {
    /// Puts a stored file into the person's files.
    ///
    /// # Panics
    /// Never: the lock is not held across a panic.
    pub fn put(&self, entry: &Entry) {
        if let Some(file) = &entry.file_ref {
            self.0
                .lock()
                .expect("lock")
                .insert(file.sha256, entry.clone());
        }
    }
}

#[async_trait]
impl StatByRef for FakeFiles {
    async fn stat_by_ref(&self, file: &FileRef) -> Result<Entry, NotFound> {
        self.0
            .lock()
            .expect("lock")
            .get(&file.sha256)
            .cloned()
            .ok_or(NotFound)
    }
}

/// What a store hands the kit: two handles over ONE fresh backing (the first acts for person A, the second for person B) and the
/// files each of them can see.
pub struct Handles<S> {
    /// The store of person A.
    pub a: S,
    /// The store of person B.
    pub b: S,
    /// The seam of person A, the one `a` was given.
    pub files_a: Arc<FakeFiles>,
    /// The seam of person B, the one `b` was given.
    pub files_b: Arc<FakeFiles>,
}
