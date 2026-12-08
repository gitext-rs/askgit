//! Builder-pattern objects for configuration various git operations.

#[cfg(feature = "unstable-todo")]
use std::path::Path;

#[cfg(feature = "unstable-todo")]
use crate::CheckoutNotificationType;
#[cfg(feature = "unstable-todo")]
use crate::DiffFile;
#[cfg(feature = "unstable-todo")]
use crate::Error;
#[cfg(feature = "unstable-todo")]
use crate::Repository;

#[cfg(feature = "unstable-todo")]
/// A builder struct which is used to build configuration for cloning a new git
/// repository.
///
/// # Example
///
/// Cloning using SSH:
///
/// ```no_run
/// use askgit::{Cred, Error, RemoteCallbacks};
/// use std::env;
/// use std::path::Path;
///
///   // Prepare callbacks.
///   let mut callbacks = RemoteCallbacks::new();
///   callbacks.credentials(|_url, username_from_url, _allowed_types| {
///     Cred::ssh_key(
///       username_from_url.unwrap(),
///       None,
///       Path::new(&format!("{}/.ssh/id_rsa", env::var("HOME").unwrap())),
///       None,
///     )
///   });
///
///   // Prepare fetch options.
///   let mut options = askgit::FetchOptions::new();
///   options.remote_callbacks(callbacks);
///
///   // Prepare builder.
///   let mut builder = askgit::build::RepoBuilder::new();
///   builder.fetch_options(options);
///
///   // Clone the project.
///   builder.clone(
///     "git@github.com:rust-lang/git2-rs.git",
///     Path::new("/tmp/git2-rs"),
///   );
/// ```
#[derive(Default)]
pub struct RepoBuilder<'cb> {
    _private: std::marker::PhantomData<Box<dyn FnMut() + 'cb>>,
}

#[cfg(feature = "unstable-todo")]
impl<'cb> RepoBuilder<'cb> {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new repository builder with all of the default configuration.
    ///
    /// When ready, the `clone()` method can be used to clone a new repository
    /// using this configuration.
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Indicate whether the repository will be cloned as a bare repository or
    /// not.
    pub fn bare(&mut self, bare: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Specify the name of the branch to check out after the clone.
    ///
    /// If not specified, the remote's default branch will be used.
    pub fn branch(&mut self, branch: &str) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Configures options for bypassing the git-aware transport on clone.
    ///
    /// Bypassing it means that instead of a fetch Git will copy the object
    /// database directory instead of figuring out what it needs, which is
    /// faster. If possible, it will hardlink the files to save space.
    pub fn clone_local(&mut self, clone_local: CloneLocal) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Configure the checkout which will be performed by consuming a checkout
    /// builder.
    pub fn with_checkout(&mut self, checkout: CheckoutBuilder<'cb>) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Options which control the fetch, including callbacks.
    ///
    /// The callbacks are used for reporting fetch progress, and for acquiring
    /// credentials in the event they are needed.
    pub fn fetch_options(&mut self, fetch_opts: crate::FetchOptions<'cb>) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Configures a callback used to create the git remote, prior to its being
    /// used to perform the clone operation.
    pub fn remote_create<F>(&mut self, f: F) -> &mut Self
    where
        F: for<'a> FnMut(&'a Repository, &str, &str) -> Result<crate::Remote, Error> + 'cb,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Clone a remote repository.
    ///
    /// This will use the options configured so far to clone the specified URL
    /// into the specified local path.
    pub fn clone(&mut self, url: &str, into: &Path) -> Result<Repository, Error> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Type of callback passed to `RepoBuilder::remote_create`.
///
/// The second and third arguments are the remote's name and the remote's URL.
pub type RemoteCreate<'cb> =
    dyn for<'a> FnMut(&'a Repository, &str, &str) -> Result<crate::Remote, Error> + 'cb;

#[cfg(feature = "unstable-todo")]
/// A builder struct for git tree updates.
///
/// Paths passed to `remove` and `upsert` can be multi-component paths, i.e. they
/// may contain slashes.
///
/// This is a higher-level tree update facility.  There is also [`TreeBuilder`]
/// which is lower-level (and operates only on one level of the tree at a time).
///
/// [`TreeBuilder`]: crate::TreeBuilder
#[derive(Default)]
pub struct TreeUpdateBuilder {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl TreeUpdateBuilder {
    #[cfg(feature = "unstable-todo")]
    /// Create a new empty series of updates.
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Add an update removing the specified `path` from a tree.
    pub fn remove<T: AsRef<Path>>(&mut self, path: T) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Add an update setting the specified `path` to a specific Oid, whether it currently exists
    /// or not.
    pub fn upsert<T: AsRef<Path>>(
        &mut self,
        path: T,
        id: crate::Oid,
        filemode: crate::FileMode,
    ) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new tree from the specified baseline and this series of updates.
    ///
    /// The baseline tree must exist in the specified repository.
    pub fn create_updated(
        &mut self,
        repo: &Repository,
        baseline: &crate::Tree,
    ) -> Result<crate::Oid, Error> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// A builder struct for configuring checkouts of a repository.
#[derive(Default)]
pub struct CheckoutBuilder<'cb> {
    _private: std::marker::PhantomData<Box<dyn FnMut() + 'cb>>,
}

#[cfg(feature = "unstable-todo")]
impl<'cb> CheckoutBuilder<'cb> {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new builder for checkouts with all of its default
    /// configuration.
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Indicate that this checkout should perform a dry run by checking for
    /// conflicts but not make any actual changes.
    pub fn dry_run(&mut self) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Take any action necessary to get the working directory to match the
    /// target including potentially discarding modified files.
    pub fn force(&mut self) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Indicate that the checkout should be performed safely, allowing new
    /// files to be created but not overwriting existing files or changes.
    ///
    /// This is the default.
    pub fn safe(&mut self) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// In safe mode, create files that don't exist.
    ///
    /// Defaults to false.
    pub fn recreate_missing(&mut self, allow: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// In safe mode, apply safe file updates even when there are conflicts
    /// instead of canceling the checkout.
    ///
    /// Defaults to false.
    pub fn allow_conflicts(&mut self, allow: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Remove untracked files from the working dir.
    ///
    /// Defaults to false.
    pub fn remove_untracked(&mut self, remove: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Remove ignored files from the working dir.
    ///
    /// Defaults to false.
    pub fn remove_ignored(&mut self, remove: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Only update the contents of files that already exist.
    ///
    /// If set, files will not be created or deleted.
    ///
    /// Defaults to false.
    pub fn update_only(&mut self, update: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// When set to false, prevents checkout from writing the updated files'
    /// information to the index.
    ///
    /// Defaults to true.
    pub fn update_index(&mut self, update: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Indicate whether the index and git attributes should be refreshed from
    /// disk before any operations.
    ///
    /// Defaults to true.
    pub fn refresh(&mut self, refresh: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Skip files with unmerged index entries.
    ///
    /// Defaults to false.
    pub fn skip_unmerged(&mut self, skip: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Indicate whether the checkout should proceed on conflicts by using the
    /// stage 2 version of the file ("ours").
    ///
    /// Defaults to false.
    pub fn use_ours(&mut self, ours: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Indicate whether the checkout should proceed on conflicts by using the
    /// stage 3 version of the file ("theirs").
    ///
    /// Defaults to false.
    pub fn use_theirs(&mut self, theirs: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Indicate whether ignored files should be overwritten during the checkout.
    ///
    /// Defaults to true.
    pub fn overwrite_ignored(&mut self, overwrite: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Indicate whether a normal merge file should be written for conflicts.
    ///
    /// Defaults to false.
    pub fn conflict_style_merge(&mut self, on: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Specify for which notification types to invoke the notification
    /// callback.
    ///
    /// Defaults to none.
    pub fn notify_on(&mut self, notification_types: CheckoutNotificationType) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Indicates whether to include common ancestor data in diff3 format files
    /// for conflicts.
    ///
    /// Defaults to false.
    pub fn conflict_style_diff3(&mut self, on: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Treat paths specified in [`CheckoutBuilder::path`] as exact file paths
    /// instead of as pathspecs.
    pub fn disable_pathspec_match(&mut self, on: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Indicate whether to apply filters like CRLF conversion.
    pub fn disable_filters(&mut self, disable: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the mode with which new directories are created.
    ///
    /// Default is 0755
    pub fn dir_perm(&mut self, perm: i32) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the mode with which new files are created.
    ///
    /// The default is 0644 or 0755 as dictated by the blob.
    pub fn file_perm(&mut self, perm: i32) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Add a path to be checked out.
    ///
    /// The path is a [pathspec] pattern, unless
    /// [`CheckoutBuilder::disable_pathspec_match`] is set.
    ///
    /// If no paths are specified, then all files are checked out. Otherwise
    /// only these specified paths are checked out.
    ///
    /// [pathspec]: https://git-scm.com/docs/gitglossary.html#Documentation/gitglossary.txt-aiddefpathspecapathspec
    pub fn path<T: AsRef<Path>>(&mut self, path: T) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the directory to check out to
    pub fn target_dir(&mut self, dst: &Path) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The name of the common ancestor side of conflicts
    pub fn ancestor_label(&mut self, label: &str) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The name of the common our side of conflicts
    pub fn our_label(&mut self, label: &str) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The name of the common their side of conflicts
    pub fn their_label(&mut self, label: &str) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set a callback to receive notifications of checkout progress.
    pub fn progress<F>(&mut self, cb: F) -> &mut Self
    where
        F: FnMut(Option<&Path>, usize, usize) + 'cb,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set a callback to receive checkout notifications.
    ///
    /// Callbacks are invoked prior to modifying any files on disk.
    /// Returning `false` from the callback will cancel the checkout.
    pub fn notify<F>(&mut self, cb: F) -> &mut Self
    where
        F: FnMut(
                CheckoutNotificationType,
                Option<&Path>,
                Option<DiffFile>,
                Option<DiffFile>,
                Option<DiffFile>,
            ) -> bool
            + 'cb,
    {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Checkout progress notification callback.
///
/// The first argument is the path for the notification, the next is the number
/// of completed steps so far, and the final is the total number of steps.
pub type Progress<'a> = dyn FnMut(Option<&Path>, usize, usize) + 'a;

#[cfg(feature = "unstable-todo")]
/// Checkout notifications callback.
///
/// The first argument is the notification type, the next is the path for the
/// the notification, followed by the baseline diff, target diff, and workdir diff.
///
/// The callback must return a bool specifying whether the checkout should
/// continue.
pub type Notify<'a> = dyn FnMut(
        CheckoutNotificationType,
        Option<&Path>,
        Option<DiffFile>,
        Option<DiffFile>,
        Option<DiffFile>,
    ) -> bool
    + 'a;

#[cfg(feature = "unstable-todo")]
/// Options that can be passed to `RepoBuilder::clone_local`.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub enum CloneLocal {
    /// Auto-detect (default)
    ///
    /// Here Git will bypass the git-aware transport for local paths, but
    /// use a normal fetch for `file://` URLs.
    Auto = 0,

    /// Bypass the git-aware transport even for `file://` URLs.
    Local = 1,

    /// Never bypass the git-aware transport
    None = 2,

    /// Bypass the git-aware transport, but don't try to use hardlinks.
    NoLinks = 3,
}
