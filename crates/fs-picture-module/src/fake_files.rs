//! The seam to the files of one person, for the rows of the store kit.
//!
//! Pattern: Fake (test double) - knows exactly the files put into it, like the real seam which answers a file of someone else as
//! not found; it can be cut off, like files that cannot be reached. Behind the feature `conformance`.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use fs_kernel_storage::Entry;
use fs_kernel_types::FileRef;

use crate::{NoEntry, StatByRef};

/// The seam to the files of ONE person, for the rows: it knows exactly the files put into it, like the real seam which answers
/// a file of someone else as not found. Cut off, it answers every question as unavailable.
#[derive(Default)]
pub struct FakeFiles {
    files: Mutex<HashMap<[u8; 32], Entry>>,
    cut: AtomicBool,
}

impl FakeFiles {
    /// Puts a stored file into the person's files.
    ///
    /// # Panics
    /// Never: the lock is not held across a panic.
    pub fn put(&self, entry: &Entry) {
        if let Some(file) = &entry.file_ref {
            self.files
                .lock()
                .expect("lock")
                .insert(file.sha256, entry.clone());
        }
    }

    /// Cuts the files off: from now on every question answers [`NoEntry::Unavailable`], the files put in stay.
    pub fn cut(&self) {
        self.cut.store(true, Ordering::SeqCst);
    }

    /// Joins the files again after [`FakeFiles::cut`].
    pub fn mend(&self) {
        self.cut.store(false, Ordering::SeqCst);
    }
}

#[async_trait]
impl StatByRef for FakeFiles {
    async fn stat_by_ref(&self, file: &FileRef) -> Result<Entry, NoEntry> {
        if self.cut.load(Ordering::SeqCst) {
            return Err(NoEntry::Unavailable);
        }
        self.files
            .lock()
            .expect("lock")
            .get(&file.sha256)
            .cloned()
            .ok_or(NoEntry::NotFound)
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
