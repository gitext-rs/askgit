#[cfg(feature = "unstable-todo")]
use std::path::Path;

#[cfg(feature = "unstable-todo")]
use crate::Blob;
#[cfg(feature = "unstable-todo")]
use crate::DiffOptions;
#[cfg(feature = "unstable-todo")]
use crate::Error;

#[cfg(feature = "unstable-todo")]
/// A structure representing the text changes in a single diff delta.
///
/// This is an opaque structure.
#[derive(Debug)]
pub struct Patch {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Patch {
    #[cfg(feature = "unstable-todo")]
    /// Return a Patch for one file in a Diff.
    ///
    /// Returns Ok(None) for an unchanged or binary file.
    pub fn from_diff(diff: &crate::Diff, idx: usize) -> Result<Option<Self>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Generate a Patch by diffing two blobs.
    pub fn from_blobs(
        old_blob: &Blob,
        old_path: Option<&Path>,
        new_blob: &Blob,
        new_path: Option<&Path>,
        opts: Option<&mut DiffOptions>,
    ) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Generate a Patch by diffing a blob and a buffer.
    pub fn from_blob_and_buffer(
        old_blob: &Blob,
        old_path: Option<&Path>,
        new_buffer: &[u8],
        new_path: Option<&Path>,
        opts: Option<&mut DiffOptions>,
    ) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Generate a Patch by diffing two buffers.
    pub fn from_buffers(
        old_buffer: &[u8],
        old_path: Option<&Path>,
        new_buffer: &[u8],
        new_path: Option<&Path>,
        opts: Option<&mut DiffOptions>,
    ) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the `DiffDelta` associated with the Patch.
    pub fn delta(&self) -> crate::DiffDelta {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the number of hunks in the Patch.
    pub fn num_hunks(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the number of lines of context, additions, and deletions in the Patch.
    pub fn line_stats(&self) -> Result<(usize, usize, usize), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get a `DiffHunk` and its total line count from the Patch.
    pub fn hunk(&self, hunk_idx: usize) -> Result<(crate::DiffHunk, usize), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the number of lines in a hunk.
    pub fn num_lines_in_hunk(&self, hunk_idx: usize) -> Result<usize, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get a `DiffLine` from a hunk of the Patch.
    pub fn line_in_hunk(
        &self,
        hunk_idx: usize,
        line_of_hunk: usize,
    ) -> Result<crate::DiffLine, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the size of a Patch's diff data in bytes.
    pub fn size(
        &self,
        include_context: bool,
        include_hunk_headers: bool,
        include_file_headers: bool,
    ) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Print the Patch to text via a callback.
    pub fn print(&mut self, line_cb: &mut crate::diff::LineCb<'_>) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the Patch text as a byte string.
    pub fn to_buf(&mut self) -> Result<crate::BString, Error> {
        todo!()
    }
}
