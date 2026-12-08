#[cfg(feature = "unstable-todo")]
use std::iter::FusedIterator;

#[cfg(feature = "unstable-todo")]
use crate::DiffDelta;
#[cfg(feature = "unstable-todo")]
use crate::Error;
#[cfg(feature = "unstable-todo")]
use crate::PathspecFlags;

#[cfg(feature = "unstable-todo")]
/// Structure representing a compiled pathspec used for matching against various
/// structures.
pub struct Pathspec {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Pathspec {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new pathspec from a list of specs to match against.
    pub fn new<I, T>(specs: I) -> Result<Self, Error>
    where
        T: AsRef<std::path::Path>,
        I: IntoIterator<Item = T>,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Match a pathspec against files in a diff.
    ///
    /// The list returned contains the list of all matched filenames (unless you
    /// pass `PATHSPEC_FAILURES_ONLY` in the flags) and may also contain the
    /// list of pathspecs with no match if the `PATHSPEC_FIND_FAILURES` flag is
    /// specified.
    pub fn match_diff(
        &self,
        diff: &crate::Diff,
        flags: PathspecFlags,
    ) -> Result<PathspecMatchList, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Match a pathspec against files in a tree.
    ///
    /// The list returned contains the list of all matched filenames (unless you
    /// pass `PATHSPEC_FAILURES_ONLY` in the flags) and may also contain the
    /// list of pathspecs with no match if the `PATHSPEC_FIND_FAILURES` flag is
    /// specified.
    pub fn match_tree(
        &self,
        tree: &crate::Tree,
        flags: PathspecFlags,
    ) -> Result<PathspecMatchList, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// This matches the pathspec against the files in the repository index.
    ///
    /// The list returned contains the list of all matched filenames (unless you
    /// pass `PATHSPEC_FAILURES_ONLY` in the flags) and may also contain the
    /// list of pathspecs with no match if the `PATHSPEC_FIND_FAILURES` flag is
    /// specified.
    pub fn match_index(
        &self,
        index: &crate::Index,
        flags: PathspecFlags,
    ) -> Result<PathspecMatchList, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Match a pathspec against the working directory of a repository.
    ///
    /// This matches the pathspec against the current files in the working
    /// directory of the repository. It is an error to invoke this on a bare
    /// repo. This handles git ignores (i.e. ignored files will not be
    /// considered to match the pathspec unless the file is tracked in the
    /// index).
    ///
    /// The list returned contains the list of all matched filenames (unless you
    /// pass `PATHSPEC_FAILURES_ONLY` in the flags) and may also contain the
    /// list of pathspecs with no match if the `PATHSPEC_FIND_FAILURES` flag is
    /// specified.
    pub fn match_workdir(
        &self,
        repo: &crate::Repository,
        flags: PathspecFlags,
    ) -> Result<PathspecMatchList, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Try to match a path against a pathspec
    ///
    /// Unlike most of the other pathspec matching functions, this will not fall
    /// back on the native case-sensitivity for your platform. You must
    /// explicitly pass flags to control case sensitivity or else this will fall
    /// back on being case sensitive.
    pub fn matches_path(&self, path: &std::path::Path, flags: PathspecFlags) -> bool {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// List of filenames matching a pathspec.
pub struct PathspecMatchList {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl PathspecMatchList {
    #[cfg(feature = "unstable-todo")]
    /// Returns an iterator over the matching filenames in this list.
    pub fn entries(&self) -> PathspecEntries<'_> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get a matching filename by position.
    ///
    /// If this list was generated from a diff, then the return value will
    /// always be `None`.
    pub fn entry(&self, i: usize) -> Option<&crate::BStr> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns an iterator over the matching diff entries in this list.
    pub fn diff_entries(&self) -> PathspecDiffEntries {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get a matching diff delta by position.
    ///
    /// If the list was not generated from a diff, then the return value will
    /// always be `None`.
    pub fn diff_entry(&self, i: usize) -> Option<DiffDelta> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns an iterator over the non-matching entries in this list.
    pub fn failed_entries(&self) -> PathspecFailedEntries<'_> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get an original pathspec string that had no matches.
    pub fn failed_entry(&self, i: usize) -> Option<&crate::BStr> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Iterator over the matched paths in a pathspec.
pub struct PathspecEntries<'list> {
    _private: std::marker::PhantomData<&'list ()>,
}

#[cfg(feature = "unstable-todo")]
impl<'list> Iterator for PathspecEntries<'list> {
    type Item = &'list crate::BStr;

    fn next(&mut self) -> Option<&'list crate::BStr> {
        todo!()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl<'list> DoubleEndedIterator for PathspecEntries<'list> {
    fn next_back(&mut self) -> Option<&'list crate::BStr> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl<'list> FusedIterator for PathspecEntries<'list> {}

#[cfg(feature = "unstable-todo")]
impl<'list> ExactSizeIterator for PathspecEntries<'list> {}

#[cfg(feature = "unstable-todo")]
/// Iterator over the matching diff deltas.
pub struct PathspecDiffEntries {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Iterator for PathspecDiffEntries {
    type Item = DiffDelta;

    fn next(&mut self) -> Option<DiffDelta> {
        todo!()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl DoubleEndedIterator for PathspecDiffEntries {
    fn next_back(&mut self) -> Option<DiffDelta> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl FusedIterator for PathspecDiffEntries {}

#[cfg(feature = "unstable-todo")]
impl ExactSizeIterator for PathspecDiffEntries {}

#[cfg(feature = "unstable-todo")]
/// Iterator over the failed list of pathspec items that did not match.
pub struct PathspecFailedEntries<'list> {
    _private: std::marker::PhantomData<&'list ()>,
}

#[cfg(feature = "unstable-todo")]
impl<'list> Iterator for PathspecFailedEntries<'list> {
    type Item = &'list crate::BStr;

    fn next(&mut self) -> Option<&'list crate::BStr> {
        todo!()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl<'list> DoubleEndedIterator for PathspecFailedEntries<'list> {
    fn next_back(&mut self) -> Option<&'list crate::BStr> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl<'list> FusedIterator for PathspecFailedEntries<'list> {}

#[cfg(feature = "unstable-todo")]
impl<'list> ExactSizeIterator for PathspecFailedEntries<'list> {}
