//! The seam to the files of the person, as long as the files module cannot be asked, and the deadline every seam is asked within.
//!
//! Pattern: Null Object (a kind of `StatByRef`) - the released storage contract has no look-up by file reference (`stat` takes an
//! entry id, a `FileRef` is content addressed), so there is no real adapter to build yet. This object cannot ask any file: every
//! `image.attach` answers `unavailable` (`files-unreachable`): the files cannot be reached, which is true; it never says a file is
//! not there and never invents one. Card: the real adapter comes when `fs-kernel-storage` has `stat_by_ref`; then `build` hands it
//! in instead of this object, inside the same [`FilesWithin`].

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use fs_kernel_storage::Entry;
use fs_kernel_types::FileRef;
use fs_picture_module::{NoEntry, StatByRef};

/// The files of the person while the files module is not connected: they cannot be reached.
#[derive(Clone, Copy, Debug, Default)]
pub struct FilesNotConnected;

#[async_trait]
impl StatByRef for FilesNotConnected {
    async fn stat_by_ref(&self, _file: &FileRef) -> Result<Entry, NoEntry> {
        Err(NoEntry::Unavailable)
    }
}

/// Pattern: Value Object - how long the files are waited for before they count as unreachable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilesWait(Duration);

impl FilesWait {
    /// Wait at most `wait` (a zero wait is raised to one millisecond: the files always get a chance to answer).
    #[must_use]
    pub fn new(wait: Duration) -> Self {
        Self(wait.max(Duration::from_millis(1)))
    }

    /// The shipped default: five seconds.
    #[must_use]
    pub fn standard() -> Self {
        Self::new(Duration::from_secs(5))
    }
}

/// Pattern: Decorator (a kind of `StatByRef`) - any seam, asked within a [`FilesWait`]: no answer in time is
/// [`NoEntry::Unavailable`], never "not there". The answer of the seam inside is passed on as it is.
pub struct FilesWithin {
    inner: Arc<dyn StatByRef>,
    wait: FilesWait,
}

impl FilesWithin {
    /// The seam `inner`, waited for at most `wait`.
    #[must_use]
    pub fn new(inner: Arc<dyn StatByRef>, wait: FilesWait) -> Self {
        Self { inner, wait }
    }
}

#[async_trait]
impl StatByRef for FilesWithin {
    async fn stat_by_ref(&self, file: &FileRef) -> Result<Entry, NoEntry> {
        tokio::time::timeout(self.wait.0, self.inner.stat_by_ref(file))
            .await
            .unwrap_or(Err(NoEntry::Unavailable))
    }
}
