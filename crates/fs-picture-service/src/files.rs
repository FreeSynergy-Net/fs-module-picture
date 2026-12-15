//! The seam to the files of the person, as long as the files module cannot be asked.
//!
//! Pattern: Null Object (a kind of `StatByRef`) - the released storage contract has no look-up by file reference (`stat` takes an
//! entry id, a `FileRef` is content addressed), so there is no real adapter to build yet. This object knows no file at all: every
//! `image.attach` answers `unknown-record`, like a file that is not there. It never invents a file. Card: the real adapter comes
//! when `fs-kernel-storage` has `stat_by_ref`; then `build` hands it in instead of this object.

use async_trait::async_trait;
use fs_kernel_storage::Entry;
use fs_kernel_types::FileRef;
use fs_picture_module::{NotFound, StatByRef};

/// The files of the person while the files module is not connected: none is known.
#[derive(Clone, Copy, Debug, Default)]
pub struct FilesNotConnected;

#[async_trait]
impl StatByRef for FilesNotConnected {
    async fn stat_by_ref(&self, _file: &FileRef) -> Result<Entry, NotFound> {
        Err(NotFound)
    }
}
