use std::io::Read as _;
use std::path::Path;

use bstr::ByteSlice as _;

#[cfg(feature = "unstable-todo")]
use crate::AnnotatedCommit;
#[cfg(feature = "unstable-todo")]
use crate::BString;
#[cfg(feature = "unstable-todo")]
use crate::Blob;
#[cfg(feature = "unstable-todo")]
use crate::Branch;
#[cfg(feature = "unstable-todo")]
use crate::Commit;
#[cfg(feature = "unstable-todo")]
use crate::Diff;
#[cfg(feature = "unstable-todo")]
use crate::DiffOptions;
use crate::Error;
#[cfg(feature = "unstable-todo")]
use crate::Index;
#[cfg(feature = "unstable-todo")]
use crate::IndexEntry;
#[cfg(feature = "unstable-todo")]
use crate::MergeOptions;
#[cfg(feature = "unstable-todo")]
use crate::Object;
#[cfg(feature = "unstable-todo")]
use crate::ObjectFormat;
#[cfg(feature = "unstable-todo")]
use crate::Odb;
#[cfg(feature = "unstable-todo")]
use crate::Oid;
#[cfg(feature = "unstable-todo")]
use crate::Reference;
#[cfg(feature = "unstable-todo")]
use crate::Remote;
#[cfg(feature = "unstable-todo")]
use crate::RepositoryOpenFlags;
#[cfg(feature = "unstable-todo")]
use crate::Signature;
#[cfg(feature = "unstable-todo")]
use crate::Submodule;
#[cfg(feature = "unstable-todo")]
use crate::Tree;
#[cfg(feature = "unstable-todo")]
use crate::Worktree;
#[cfg(feature = "unstable-todo")]
use crate::build::CheckoutBuilder;

/// An owned git repository, representing all state associated with the
/// underlying filesystem.
///
/// When a repository goes out of scope it is freed in memory but not deleted
/// from the filesystem.
#[derive(Debug)]
pub struct Repository {
    git_dir: std::path::PathBuf,
    common_dir: Option<std::path::PathBuf>,
    workdir: Option<std::path::PathBuf>,
}

impl Repository {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, Error> {
        Self::open_impl(path.as_ref())
    }

    fn open_impl(path: &Path) -> Result<Self, Error> {
        resolve_repository(path).map_err(|err| open_error(path, err))
    }

    /// Attempt to open an already-existing bare repository at `path`.
    ///
    /// The path can point to only a bare repository.
    pub fn open_bare<P: AsRef<Path>>(path: P) -> Result<Self, Error> {
        Self::open_bare_impl(path.as_ref())
    }

    fn open_bare_impl(path: &Path) -> Result<Self, Error> {
        let git_dir = std::path::absolute(path).map_err(|err| open_error(path, err))?;
        if !std::fs::metadata(&git_dir)
            .map_err(|err| open_error(path, err))?
            .is_dir()
        {
            return Err(open_error(path, invalid_metadata(&git_dir)));
        }

        let common_dir = resolve_common_dir(&git_dir).map_err(|err| open_error(path, err))?;
        Ok(Self {
            git_dir,
            common_dir,
            workdir: None,
        })
    }

    #[cfg(feature = "unstable-todo")]
    /// Find and open an existing repository, respecting git environment
    /// variables.  This acts like `open_ext` with the
    /// [`FROM_ENV`](RepositoryOpenFlags::FROM_ENV) flag, but additionally respects `$GIT_DIR`.
    /// With `$GIT_DIR` unset, this will search for a repository starting in
    /// the current directory.
    pub fn open_from_env() -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Find and open an existing repository, with additional options.
    ///
    /// If flags contains [`NO_SEARCH`](RepositoryOpenFlags::NO_SEARCH), the path must point
    /// directly to a repository; otherwise, this may point to a subdirectory
    /// of a repository, and `open_ext` will search up through parent
    /// directories.
    ///
    /// If flags contains [`CROSS_FS`](RepositoryOpenFlags::CROSS_FS), the search through parent
    /// directories will not cross a filesystem boundary (detected when the
    /// stat `st_dev` field changes).
    ///
    /// If flags contains [BARE](RepositoryOpenFlags::BARE), force opening the repository as
    /// bare even if it isn't, ignoring any working directory, and defer
    /// loading the repository configuration for performance.
    ///
    /// If flags contains [`NO_DOTGIT`](RepositoryOpenFlags::NO_DOTGIT), don't try appending
    /// `/.git` to `path`.
    ///
    /// If flags contains [`FROM_ENV`](RepositoryOpenFlags::FROM_ENV), `open_ext` will ignore
    /// other flags and `ceiling_dirs`, and respect the same environment
    /// variables git does. Note, however, that `path` overrides `$GIT_DIR`; to
    /// respect `$GIT_DIR` as well, use `open_from_env`.
    ///
    /// `ceiling_dirs` specifies a list of paths that the search through parent
    /// directories will stop before entering.  Use the functions in `std::env`
    /// to construct or manipulate such a path list. (You can use `&[] as
    /// &[&std::ffi::OsStr]` as an argument if there are no ceiling
    /// directories.)
    pub fn open_ext<P, O, I>(
        path: P,
        flags: RepositoryOpenFlags,
        ceiling_dirs: I,
    ) -> Result<Self, Error>
    where
        P: AsRef<Path>,
        O: AsRef<std::ffi::OsStr>,
        I: IntoIterator<Item = O>,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Attempt to open an already-existing repository from a worktree.
    pub fn open_from_worktree(worktree: &Worktree) -> Result<Self, Error> {
        todo!()
    }

    /// Attempt to open an already-existing repository at or above `path`
    ///
    /// This starts at `path` and looks up the filesystem hierarchy
    /// until it finds a repository.
    pub fn discover<P: AsRef<Path>>(path: P) -> Result<Self, Error> {
        Self::discover_impl(path.as_ref())
    }

    fn discover_impl(path: &Path) -> Result<Self, Error> {
        // Resolve symlinks and `..` before walking physical ancestors.
        let mut start = path.canonicalize().map_err(|err| open_error(path, err))?;
        if !start
            .metadata()
            .map_err(|err| open_error(path, err))?
            .is_dir()
        {
            start.pop();
        }

        for dir in start.ancestors() {
            let marker = dir.join(".git");
            if dir.ends_with(".git")
                || marker
                    .try_exists()
                    .map_err(|err| open_error(&marker, err))?
            {
                return Self::open(dir);
            }

            // A bare repository can have any name.
            // Look for `objects/` and `refs/` so ordinary directories don't end the search.
            if dir.join("objects").is_dir() && dir.join("refs").is_dir() {
                return Self::open_bare(dir);
            }
        }

        Err(Error::new(
            crate::ErrorCode::NotFound,
            crate::ErrorClass::Repository,
            format!("no repository found at or above {}", path.display()),
        ))
    }

    #[cfg(feature = "unstable-todo")]
    /// Attempt to find the path to a git repo for a given path
    ///
    /// This starts at `path` and looks up the filesystem hierarchy
    /// until it finds a repository, stopping if it finds a member of `ceiling_dirs`
    pub fn discover_path<P: AsRef<Path>, I, O>(
        path: P,
        ceiling_dirs: I,
    ) -> Result<std::path::PathBuf, Error>
    where
        O: AsRef<std::ffi::OsStr>,
        I: IntoIterator<Item = O>,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Creates a new repository in the specified folder.
    ///
    /// This by default will create any necessary directories to create the
    /// repository, and it will read any user-specified templates when creating
    /// the repository. This behavior can be configured through `init_opts`.
    pub fn init<P: AsRef<Path>>(path: P) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Creates a new `--bare` repository in the specified folder.
    ///
    /// The folder must exist prior to invoking this function.
    pub fn init_bare<P: AsRef<Path>>(path: P) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Creates a new repository in the specified folder with the given options.
    ///
    /// See `RepositoryInitOptions` struct for more information.
    pub fn init_opts<P: AsRef<Path>>(path: P, opts: &RepositoryInitOptions) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Clone a remote repository.
    ///
    /// See the `RepoBuilder` struct for more information. This function will
    /// delegate to a fresh `RepoBuilder`
    pub fn clone<P: AsRef<Path>>(url: &str, into: P) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Clone a remote repository, initialize and update its submodules
    /// recursively.
    ///
    /// This is similar to `git clone --recursive`.
    pub fn clone_recurse<P: AsRef<Path>>(url: &str, into: P) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Attempt to wrap an object database as a repository.
    pub fn from_odb(odb: Odb) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Execute a rev-parse operation against the `spec` listed.
    ///
    /// The resulting revision specification is returned, or an error is
    /// returned if one occurs.
    pub fn revparse_range(&self, spec: &str) -> Result<crate::Revspec, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Find a single object, as specified by a revision string.
    pub fn revparse_single(&self, spec: &str) -> Result<Object, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Find a single object and intermediate reference by a revision string.
    ///
    /// See `man gitrevisions`, or
    /// <http://git-scm.com/docs/git-rev-parse.html#_specifying_revisions> for
    /// information on the syntax accepted.
    ///
    /// In some cases (`@{<-n>}` or `<branchname>@{upstream}`), the expression
    /// may point to an intermediate reference. When such expressions are being
    /// passed in, this intermediate reference is returned.
    pub fn revparse(&self, spec: &str) -> Result<(Object, Option<Reference>), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Tests whether this repository is a bare repository or not.
    pub fn is_bare(&self) -> bool {
        todo!()
    }

    /// Tests whether this repository is a shallow clone.
    pub fn is_shallow(&self) -> bool {
        // Like `git`, count even an empty `shallow` file shared by the worktrees.
        self.commondir().join("shallow").is_file()
    }

    #[cfg(feature = "unstable-todo")]
    /// Tests whether this repository is a worktree.
    pub fn is_worktree(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Tests whether this repository is empty.
    pub fn is_empty(&self) -> Result<bool, Error> {
        todo!()
    }

    /// Returns the path to the `.git` folder for normal repositories or the
    /// repository itself for bare repositories.
    pub fn path(&self) -> &Path {
        &self.git_dir
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the object format (hash algorithm) of this repository.
    pub fn object_format(&self) -> ObjectFormat {
        todo!()
    }

    /// Returns the path of the shared common directory for this repository.
    ///
    /// If the repository is bare, it is the root directory for the repository.
    /// If the repository is a worktree, it is the parent repo's gitdir.
    /// Otherwise, it is the gitdir.
    pub fn commondir(&self) -> &Path {
        self.common_dir.as_deref().unwrap_or(&self.git_dir)
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the current state of this repository
    pub fn state(&self) -> crate::RepositoryState {
        todo!()
    }

    /// Get the path of the working directory for this repository.
    ///
    /// If this repository is bare, then `None` is returned.
    pub fn workdir(&self) -> Option<&Path> {
        self.workdir.as_deref()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the path to the working directory for this repository.
    ///
    /// If `update_link` is true, create/update the gitlink file in the workdir
    /// and set config "core.worktree" (if workdir is not the parent of the .git
    /// directory).
    pub fn set_workdir(&self, path: &Path, update_gitlink: bool) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the currently active namespace for this repository.
    ///
    /// If there is no namespace, Ok(None) is returned.
    pub fn namespace(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the currently active namespace for this repository as a byte array.
    ///
    /// If there is no namespace, `None` is returned.
    pub fn namespace_bytes(&self) -> Option<&crate::BStr> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the active namespace for this repository.
    pub fn set_namespace(&self, namespace: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the active namespace for this repository as a byte array.
    pub fn set_namespace_bytes(&self, namespace: &crate::BStr) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Remove the active namespace for this repository.
    pub fn remove_namespace(&self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Retrieves the Git merge message.
    /// Remember to remove the message when finished.
    pub fn message(&self) -> Result<String, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Remove the Git merge message.
    pub fn remove_message(&self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// List all remotes for a given repository
    pub fn remotes(&self) -> Result<Vec<BString>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the information for a particular remote
    pub fn find_remote(&self, name: &str) -> Result<Remote, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Add a remote with the default fetch refspec to the repository's
    /// configuration.
    pub fn remote(&self, name: &str, url: &str) -> Result<Remote, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Add a remote with the provided fetch refspec to the repository's
    /// configuration.
    pub fn remote_with_fetch(&self, name: &str, url: &str, fetch: &str) -> Result<Remote, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create an anonymous remote
    ///
    /// Create a remote with the given URL and refspec in memory. You can use
    /// this when you have a URL instead of a remote's name. Note that anonymous
    /// remotes cannot be converted to persisted remotes.
    pub fn remote_anonymous(&self, url: &str) -> Result<Remote, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Give a remote a new name
    ///
    /// All remote-tracking branches and configuration settings for the remote
    /// are updated.
    ///
    /// A temporary in-memory remote cannot be given a name with this method.
    ///
    /// No loaded instances of the remote with the old name will change their
    /// name or their list of refspecs.
    ///
    /// Returns the non-default refspecs that could not be renamed as byte
    /// strings for further processing by the caller.
    pub fn remote_rename(&self, name: &str, new_name: &str) -> Result<Vec<BString>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Delete an existing persisted remote.
    ///
    /// All remote-tracking branches and configuration settings for the remote
    /// will be removed.
    pub fn remote_delete(&self, name: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Add a fetch refspec to the remote's configuration
    ///
    /// Add the given refspec to the fetch list in the configuration. No loaded
    /// remote instances will be affected.
    pub fn remote_add_fetch(&self, name: &str, spec: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Add a push refspec to the remote's configuration.
    ///
    /// Add the given refspec to the push list in the configuration. No
    /// loaded remote instances will be affected.
    pub fn remote_add_push(&self, name: &str, spec: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the remote's URL in the configuration
    ///
    /// Remote objects already in memory will not be affected. This assumes
    /// the common case of a single-url remote and will otherwise return an
    /// error.
    pub fn remote_set_url(&self, name: &str, url: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the remote's URL for pushing in the configuration.
    ///
    /// Remote objects already in memory will not be affected. This assumes
    /// the common case of a single-url remote and will otherwise return an
    /// error.
    ///
    /// `None` indicates that it should be cleared.
    pub fn remote_set_pushurl(&self, name: &str, pushurl: Option<&str>) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Sets the current head to the specified object and optionally resets
    /// the index and working tree to match.
    ///
    /// A soft reset means the head will be moved to the commit.
    ///
    /// A mixed reset will trigger a soft reset, plus the index will be
    /// replaced with the content of the commit tree.
    ///
    /// A hard reset will trigger a mixed reset and the working directory will
    /// be replaced with the content of the index. (Untracked and ignored files
    /// will be left alone, however.)
    ///
    /// The `target` is a commit-ish to which the head should be moved to. The
    /// object can either be a commit or a tag, but tags must be dereferenceable
    /// to a commit.
    ///
    /// The `checkout` options will only be used for a hard reset.
    pub fn reset(
        &self,
        target: &Object,
        kind: crate::ResetType,
        checkout: Option<&mut CheckoutBuilder<'_>>,
    ) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Updates some entries in the index from the target commit tree.
    ///
    /// The scope of the updated entries is determined by the paths being
    /// in the iterator provided.
    ///
    /// Passing a `None` target will result in removing entries in the index
    /// matching the provided pathspecs.
    pub fn reset_default<T, I>(&self, target: Option<&Object>, paths: I) -> Result<(), Error>
    where
        T: AsRef<Path>,
        I: IntoIterator<Item = T>,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Retrieve and resolve the reference pointed at by HEAD.
    pub fn head(&self) -> Result<Reference, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Make the repository HEAD point to the specified reference.
    ///
    /// If the provided reference points to a tree or a blob, the HEAD is
    /// unaltered and an error is returned.
    ///
    /// If the provided reference points to a branch, the HEAD will point to
    /// that branch, staying attached, or become attached if it isn't yet. If
    /// the branch doesn't exist yet, no error will be returned. The HEAD will
    /// then be attached to an unborn branch.
    ///
    /// Otherwise, the HEAD will be detached and will directly point to the
    /// commit.
    pub fn set_head(&self, refname: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Make the repository HEAD point to the specified reference as a byte array.
    ///
    /// If the provided reference points to a tree or a blob, the HEAD is
    /// unaltered and an error is returned.
    ///
    /// If the provided reference points to a branch, the HEAD will point to
    /// that branch, staying attached, or become attached if it isn't yet. If
    /// the branch doesn't exist yet, no error will be returned. The HEAD will
    /// then be attached to an unborn branch.
    ///
    /// Otherwise, the HEAD will be detached and will directly point to the
    /// commit.
    pub fn set_head_bytes(&self, refname: &crate::BStr) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Determines whether the repository HEAD is detached.
    pub fn head_detached(&self) -> Result<bool, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Make the repository HEAD directly point to the commit.
    ///
    /// If the provided commitish cannot be found in the repository, the HEAD
    /// is unaltered and an error is returned.
    ///
    /// If the provided commitish cannot be peeled into a commit, the HEAD is
    /// unaltered and an error is returned.
    ///
    /// Otherwise, the HEAD will eventually be detached and will directly point
    /// to the peeled commit.
    pub fn set_head_detached(&self, commitish: Oid) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Make the repository HEAD directly point to the commit.
    ///
    /// If the provided commitish cannot be found in the repository, the HEAD
    /// is unaltered and an error is returned.
    /// If the provided commitish cannot be peeled into a commit, the HEAD is
    /// unaltered and an error is returned.
    /// Otherwise, the HEAD will eventually be detached and will directly point
    /// to the peeled commit.
    pub fn set_head_detached_from_annotated(
        &self,
        commitish: AnnotatedCommit,
    ) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create an iterator for the repo's references
    pub fn references(&self) -> Result<crate::References, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create an iterator for the repo's references that match the specified
    /// glob
    pub fn references_glob(&self, glob: &str) -> Result<crate::References, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Load all submodules for this repository and return them.
    pub fn submodules(&self) -> Result<Vec<Submodule>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Gather file status information and populate the returned structure.
    ///
    /// Note that if a pathspec is given in the options to filter the
    /// status, then the results from rename detection (if you enable it) may
    /// not be accurate. To do rename detection properly, this must be called
    /// with no pathspec so that all files can be considered.
    pub fn statuses(
        &self,
        options: Option<&mut crate::StatusOptions>,
    ) -> Result<crate::Statuses, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Test if the ignore rules apply to a given file.
    ///
    /// This function checks the ignore rules to see if they would apply to the
    /// given file. This indicates if the file would be ignored regardless of
    /// whether the file is already in the index or committed to the repository.
    ///
    /// One way to think of this is if you were to do "git add ." on the
    /// directory containing the file, would it be added or not?
    pub fn status_should_ignore(&self, path: &Path) -> Result<bool, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get file status for a single file.
    ///
    /// This tries to get status for the filename that you give. If no files
    /// match that name (in either the HEAD, index, or working directory), this
    /// returns `NotFound`.
    ///
    /// If the name matches multiple files (for example, if the path names a
    /// directory or if running on a case- insensitive filesystem and yet the
    /// HEAD has two entries that both match the path), then this returns
    /// Ambiguous because it cannot give correct results.
    ///
    /// This does not do any sort of rename detection. Renames require a set of
    /// targets and because of the path filtering, there is not enough
    /// information to check renames correctly. To check file status with rename
    /// detection, there is no choice but to do a full `statuses` and scan
    /// through looking for the path that you are interested in.
    pub fn status_file(&self, path: &Path) -> Result<crate::Status, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create an iterator which loops over the requested branches.
    pub fn branches(&self, filter: Option<crate::BranchType>) -> Result<crate::Branches, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the Index file for this repository.
    ///
    /// If a custom index has not been set, the default index for the repository
    /// will be returned (the one located in .git/index).
    pub fn index(&self) -> Result<Index, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the Index file for this repository.
    pub fn set_index(&self, index: &mut Index) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the configuration file for this repository.
    ///
    /// If a configuration file has not been set, the default config set for the
    /// repository will be returned, including global and system configurations
    /// (if they are available).
    pub fn config(&self) -> Result<crate::Config, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the configuration file for this repository.
    ///
    /// This configuration file will be used for all configuration queries involving this
    /// repository.
    pub fn set_config(&self, config: &crate::Config) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the value of a git attribute for a path as a string.
    ///
    /// This function will return a special string if the attribute is set to a special value.
    /// Interpreting the special string is discouraged. You should always use
    /// [`AttrValue::from_string`](crate::AttrValue::from_string) to interpret the return value
    /// and avoid the special string.
    ///
    /// As such, the return type of this function will probably be changed in the next major version
    /// to prevent interpreting the returned string without checking whether it's special.
    pub fn get_attr(
        &self,
        path: &Path,
        name: &str,
        flags: crate::AttrCheckFlags,
    ) -> Result<Option<&str>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the value of a git attribute for a path as a byte string.
    ///
    /// This function will return a special byte string if the attribute is set to a special value.
    /// Interpreting the special byte string is discouraged. You should always use
    /// [`AttrValue::from_bytes`](crate::AttrValue::from_bytes) to interpret the return value and
    /// avoid the special string.
    ///
    /// As such, the return type of this function will probably be changed in the next major version
    /// to prevent interpreting the returned byte string without checking whether it's special.
    pub fn get_attr_bytes(
        &self,
        path: &Path,
        name: &str,
        flags: crate::AttrCheckFlags,
    ) -> Result<Option<&crate::BStr>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Write an in-memory buffer to the ODB as a blob.
    ///
    /// The Oid returned can in turn be passed to `find_blob` to get a handle to
    /// the blob.
    pub fn blob(&self, data: &[u8]) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Read a file from the filesystem and write its content to the Object
    /// Database as a loose blob
    ///
    /// The Oid returned can in turn be passed to `find_blob` to get a handle to
    /// the blob.
    pub fn blob_path(&self, path: &Path) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a stream to write blob
    ///
    /// This function may need to buffer the data on disk and will in general
    /// not be the right choice if you know the size of the data to write.
    ///
    /// Use `BlobWriter::commit()` to commit the write to the object db
    /// and get the object id.
    ///
    /// If the `hintpath` parameter is filled, it will be used to determine
    /// what git filters should be applied to the object before it is written
    /// to the object database.
    pub fn blob_writer(&self, hintpath: Option<&Path>) -> Result<crate::BlobWriter, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Lookup a reference to one of the objects in a repository.
    pub fn find_blob(&self, oid: Oid) -> Result<Blob, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the object database for this repository
    pub fn odb(&self) -> Result<Odb, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Override the object database for this repository
    pub fn set_odb(&self, odb: &Odb) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Suggests that the reference database compress or optimize its
    /// references. This mechanism is implementation specific. For on-disk
    /// reference databases, for example, this may pack all loose references.
    pub fn refdb_compress(&self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the reference database for this repository.
    pub fn refdb(&self) -> Result<crate::Refdb, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Override the reference database for this repository
    pub fn set_refdb(&self, refdb: &crate::Refdb) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new branch pointing at a target commit
    ///
    /// A new direct reference will be created pointing to this target commit.
    /// If `force` is true and a reference already exists with the given name,
    /// it'll be replaced.
    pub fn branch(&self, branch_name: &str, target: &Commit, force: bool) -> Result<Branch, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new branch pointing at a target commit
    ///
    /// This behaves like `Repository::branch()` but takes
    /// an annotated commit, which lets you specify which
    /// extended SHA syntax string was specified by a user,
    /// allowing for more exact reflog messages.
    ///
    /// See the documentation for `Repository::branch()`
    pub fn branch_from_annotated_commit(
        &self,
        branch_name: &str,
        target: &AnnotatedCommit,
        force: bool,
    ) -> Result<Branch, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Lookup a branch by its name in a repository.
    pub fn find_branch(&self, name: &str, branch_type: crate::BranchType) -> Result<Branch, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create new commit in the repository
    ///
    /// If the `update_ref` is not `None`, name of the reference that will be
    /// updated to point to this commit. If the reference is not direct, it will
    /// be resolved to a direct reference. Use "HEAD" to update the HEAD of the
    /// current branch and make it point to this commit. If the reference
    /// doesn't exist yet, it will be created. If it does exist, the first
    /// parent must be the tip of this branch.
    pub fn commit(
        &self,
        update_ref: Option<&str>,
        author: &Signature,
        committer: &Signature,
        message: &str,
        tree: &Tree,
        parents: &[&Commit],
    ) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a commit object and return that as a byte string.
    ///
    /// That can be converted to a string like this `str::from_utf8(&buf).unwrap().to_string()`.
    /// And that string can be passed to the `commit_signed` function,
    /// the arguments behave the same as in the `commit` function.
    pub fn commit_create_buffer(
        &self,
        author: &Signature,
        committer: &Signature,
        message: &str,
        tree: &Tree,
        parents: &[&Commit],
    ) -> Result<BString, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a commit object from the given buffer and signature
    ///
    /// Given the unsigned commit object's contents, its signature and the
    /// header field in which to store the signature, attach the signature to
    /// the commit and write it into the given repository.
    ///
    /// Use `None` in `signature_field` to use the default of `gpgsig`, which is
    /// almost certainly what you want.
    ///
    /// Returns the resulting (signed) commit id.
    pub fn commit_signed(
        &self,
        commit_content: &str,
        signature: &str,
        signature_field: Option<&str>,
    ) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Extract the signature from a commit
    ///
    /// Returns a tuple containing the signature in the first value and the
    /// signed data in the second.
    pub fn extract_signature(
        &self,
        commit_id: &Oid,
        signature_field: Option<&str>,
    ) -> Result<(BString, BString), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Lookup a reference to one of the commits in a repository.
    pub fn find_commit(&self, oid: Oid) -> Result<Commit, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Lookup a reference to one of the commits in a repository by short hash.
    pub fn find_commit_by_prefix(&self, prefix_hash: &str) -> Result<Commit, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Creates an `AnnotatedCommit` from the given commit id.
    pub fn find_annotated_commit(&self, id: Oid) -> Result<AnnotatedCommit, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Lookup a reference to one of the objects in a repository.
    pub fn find_object(&self, oid: Oid, kind: Option<crate::ObjectType>) -> Result<Object, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Lookup a reference to one of the objects by id prefix in a repository.
    pub fn find_object_by_prefix(
        &self,
        prefix_hash: &str,
        kind: Option<crate::ObjectType>,
    ) -> Result<Object, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new direct reference.
    ///
    /// This function will return an error if a reference already exists with
    /// the given name unless force is true, in which case it will be
    /// overwritten.
    pub fn reference(
        &self,
        name: &str,
        id: Oid,
        force: bool,
        log_message: &str,
    ) -> Result<Reference, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Conditionally create new direct reference.
    ///
    /// A direct reference (also called an object id reference) refers directly
    /// to a specific object id (a.k.a. OID or SHA) in the repository.  The id
    /// permanently refers to the object (although the reference itself can be
    /// moved).  For example, in libgit2 the direct ref "refs/tags/v0.17.0"
    /// refers to OID 5b9fac39d8a76b9139667c26a63e6b3f204b3977.
    ///
    /// The direct reference will be created in the repository and written to
    /// the disk.
    ///
    /// Valid reference names must follow one of two patterns:
    ///
    /// 1. Top-level names must contain only capital letters and underscores,
    ///    and must begin and end with a letter.  (e.g.  "HEAD", "`ORIG_HEAD`").
    /// 2. Names prefixed with "refs/" can be almost anything.  You must avoid
    ///    the characters `~`, `^`, `:`, `\\`, `?`, `[`, and `*`, and the
    ///    sequences ".." and "@{" which have special meaning to revparse.
    ///
    /// This function will return an error if a reference already exists with
    /// the given name unless `force` is true, in which case it will be
    /// overwritten.
    ///
    /// The message for the reflog will be ignored if the reference does not
    /// belong in the standard set (HEAD, branches and remote-tracking
    /// branches) and it does not have a reflog.
    ///
    /// It will return `GIT_EMODIFIED` if the reference's value at the time of
    /// updating does not match the one passed through `current_id` (i.e. if the
    /// ref has changed since the user read it).
    pub fn reference_matching(
        &self,
        name: &str,
        id: Oid,
        force: bool,
        current_id: Oid,
        log_message: &str,
    ) -> Result<Reference, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new symbolic reference.
    ///
    /// A symbolic reference is a reference name that refers to another
    /// reference name.  If the other name moves, the symbolic name will move,
    /// too.  As a simple example, the "HEAD" reference might refer to
    /// "refs/heads/master" while on the "master" branch of a repository.
    ///
    /// Valid reference names must follow one of two patterns:
    ///
    /// 1. Top-level names must contain only capital letters and underscores,
    ///    and must begin and end with a letter. (e.g. "HEAD", "`ORIG_HEAD`").
    /// 2. Names prefixed with "refs/" can be almost anything.  You must avoid
    ///    the characters '~', '^', ':', '\\', '?', '[', and '*', and the
    ///    sequences ".." and "@{" which have special meaning to revparse.
    ///
    /// This function will return an error if a reference already exists with
    /// the given name unless force is true, in which case it will be
    /// overwritten.
    pub fn reference_symbolic(
        &self,
        name: &str,
        target: &str,
        force: bool,
        log_message: &str,
    ) -> Result<Reference, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new symbolic reference.
    ///
    /// This function will return an error if a reference already exists with
    /// the given name unless force is true, in which case it will be
    /// overwritten.
    ///
    /// It will return `GIT_EMODIFIED` if the reference's value at the time of
    /// updating does not match the one passed through `current_value` (i.e. if
    /// the ref has changed since the user read it).
    pub fn reference_symbolic_matching(
        &self,
        name: &str,
        target: &str,
        force: bool,
        current_value: &str,
        log_message: &str,
    ) -> Result<Reference, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Lookup a reference to one of the objects in a repository.
    pub fn find_reference(&self, name: &str) -> Result<Reference, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Lookup a reference to one of the objects in a repository.
    /// `Repository::find_reference` with teeth; give the method your reference in
    /// human-readable format e.g. 'main' instead of 'refs/heads/main', and it
    /// will do-what-you-mean, returning the `Reference`.
    pub fn resolve_reference_from_short_name(&self, refname: &str) -> Result<Reference, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Lookup a reference by name and resolve immediately to OID.
    ///
    /// This function provides a quick way to resolve a reference name straight
    /// through to the object id that it refers to. This avoids having to
    /// allocate or free any `Reference` objects for simple situations.
    pub fn refname_to_id(&self, name: &str) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Creates a `git_annotated_commit` from the given reference.
    pub fn reference_to_annotated_commit(
        &self,
        reference: &Reference,
    ) -> Result<AnnotatedCommit, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Creates a `git_annotated_commit` from `FETCH_HEAD`.
    pub fn annotated_commit_from_fetchhead(
        &self,
        branch_name: &str,
        remote_url: &str,
        id: &Oid,
    ) -> Result<AnnotatedCommit, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new action signature with default user and now timestamp.
    ///
    /// This looks up the user.name and user.email from the configuration and
    /// uses the current time as the timestamp, and creates a new signature
    /// based on that information. It will return `NotFound` if either the
    /// user.name or user.email are not set.
    ///
    /// This method does not check any environmental variables; to apply those,
    /// use [`Repository::author_from_env()`] or
    /// [`Repository::committer_from_env()`].
    pub fn signature(&self) -> Result<Signature, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new action signature with default user and now timestamp,
    /// supporting environmental overrides.
    ///
    /// The signature name is read from user.name from the configuration, but
    /// can be overridden with the `GIT_AUTHOR_NAME` environmental variable.
    ///
    /// The signature email is read from user.email from the configuration, but
    /// can be overridden with the `GIT_AUTHOR_EMAIL` environmental variable; the
    /// EMAIL environmental variable is used if *both* `GIT_AUTHOR_EMAIL` and
    /// user.email are not set.
    ///
    /// The signature time will be the current time, but can be overridden with
    /// the `GIT_AUTHOR_DATE` environmental variable.
    ///
    /// This method will return `NotFound` if either the user name or email
    /// cannot be set.
    pub fn author_from_env(&self) -> Result<Signature, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new action signature with default user and now timestamp,
    /// supporting environmental overrides.
    ///
    /// The signature name is read from user.name from the configuration, but
    /// can be overridden with the `GIT_COMMITTER_NAME` environmental variable.
    ///
    /// The signature email is read from user.email from the configuration, but
    /// can be overridden with the `GIT_COMMITTER_EMAIL` environmental variable;
    /// the EMAIL environmental variable is used if *both* `GIT_COMMITTER_EMAIL`
    /// and user.email are not set.
    ///
    /// The signature time will be the current time, but can be overridden with
    /// the `GIT_COMMITTER_DATE` environmental variable.
    ///
    /// This method will return `NotFound` if either the user name or email
    /// cannot be set.
    pub fn committer_from_env(&self) -> Result<Signature, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set up a new git submodule for checkout.
    ///
    /// This does "git submodule add" up to the fetch and checkout of the
    /// submodule contents. It preps a new submodule, creates an entry in
    /// `.gitmodules` and creates an empty initialized repository either at the
    /// given path in the working directory or in `.git/modules` with a gitlink
    /// from the working directory to the new repo.
    ///
    /// To fully emulate "git submodule add" call this function, then `open()`
    /// the submodule repo and perform the clone step as needed. Lastly, call
    /// `add_finalize()` to wrap up adding the new submodule and `.gitmodules`
    /// to the index to be ready to commit.
    pub fn submodule(&self, url: &str, path: &Path, use_gitlink: bool) -> Result<Submodule, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Lookup submodule information by name or path.
    ///
    /// Given either the submodule name or path (they are usually the same),
    /// this returns a structure describing the submodule.
    pub fn find_submodule(&self, name: &str) -> Result<Submodule, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the status for a submodule.
    ///
    /// This looks at a submodule and tries to determine the status.  It
    /// will return a combination of the `SubmoduleStatus` values.
    pub fn submodule_status(
        &self,
        name: &str,
        ignore: crate::SubmoduleIgnore,
    ) -> Result<crate::SubmoduleStatus, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the ignore rule for the submodule in the configuration
    ///
    /// This does not affect any currently-loaded instances.
    pub fn submodule_set_ignore(
        &mut self,
        name: &str,
        ignore: crate::SubmoduleIgnore,
    ) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the update rule for the submodule in the configuration
    ///
    /// This setting won't affect any existing instances.
    pub fn submodule_set_update(
        &mut self,
        name: &str,
        update: crate::SubmoduleUpdate,
    ) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the URL for the submodule in the configuration
    ///
    /// After calling this, you may wish to call [`Submodule::sync`] to write
    /// the changes to the checked out submodule repository.
    pub fn submodule_set_url(&mut self, name: &str, url: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the branch for the submodule in the configuration
    ///
    /// After calling this, you may wish to call [`Submodule::sync`] to write
    /// the changes to the checked out submodule repository.
    pub fn submodule_set_branch(&mut self, name: &str, branch_name: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Lookup a reference to one of the objects in a repository.
    pub fn find_tree(&self, oid: Oid) -> Result<Tree, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new `TreeBuilder`, optionally initialized with the
    /// entries of the given Tree.
    ///
    /// The tree builder can be used to create or modify trees in memory and
    /// write them as tree objects to the database.
    pub fn treebuilder(&self, tree: Option<&Tree>) -> Result<crate::TreeBuilder, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new tag in the repository from an object
    ///
    /// A new reference will also be created pointing to this tag object. If
    /// `force` is true and a reference already exists with the given name,
    /// it'll be replaced.
    ///
    /// The message will not be cleaned up.
    ///
    /// The tag name will be checked for validity. You must avoid the characters
    /// '~', '^', ':', ' \ ', '?', '[', and '*', and the sequences ".." and " @
    /// {" which have special meaning to revparse.
    pub fn tag(
        &self,
        name: &str,
        target: &Object,
        tagger: &Signature,
        message: &str,
        force: bool,
    ) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new tag in the repository from an object without creating a reference.
    ///
    /// The message will not be cleaned up.
    ///
    /// The tag name will be checked for validity. You must avoid the characters
    /// '~', '^', ':', ' \ ', '?', '[', and '*', and the sequences ".." and " @
    /// {" which have special meaning to revparse.
    pub fn tag_annotation_create(
        &self,
        name: &str,
        target: &Object,
        tagger: &Signature,
        message: &str,
    ) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new lightweight tag pointing at a target object
    ///
    /// A new direct reference will be created pointing to this target object.
    /// If force is true and a reference already exists with the given name,
    /// it'll be replaced.
    pub fn tag_lightweight(&self, name: &str, target: &Object, force: bool) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Lookup a tag object from the repository.
    pub fn find_tag(&self, id: Oid) -> Result<crate::Tag, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Lookup a tag object by prefix hash from the repository.
    pub fn find_tag_by_prefix(&self, prefix_hash: &str) -> Result<crate::Tag, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Delete an existing tag reference.
    ///
    /// The tag name will be checked for validity, see `tag` for some rules
    /// about valid names.
    pub fn tag_delete(&self, name: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get a list with all the tags in the repository.
    ///
    /// An optional fnmatch pattern can also be specified.
    pub fn tag_names(&self, pattern: Option<&str>) -> Result<Vec<BString>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Iterate over all tags, calling the callback `cb` on each.
    /// The arguments of `cb` are the tag id and name, in this order.
    ///
    /// Returning `false` from `cb` causes the iteration to break early.
    pub fn tag_foreach<T>(&self, cb: T) -> Result<(), Error>
    where
        T: FnMut(Oid, &crate::BStr) -> bool,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Updates files in the index and the working tree to match the content of
    /// the commit pointed at by HEAD.
    ///
    /// Note that this is _not_ the correct mechanism used to switch branches;
    /// do not change your `HEAD` and then call this method, that would leave
    /// you with checkout conflicts since your working directory would then
    /// appear to be dirty.  Instead, checkout the target of the branch and
    /// then update `HEAD` using [`Repository::set_head`] to point to the
    /// branch you checked out.
    pub fn checkout_head(&self, opts: Option<&mut CheckoutBuilder<'_>>) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Updates files in the working tree to match the content of the index.
    ///
    /// If the index is `None`, the repository's index will be used.
    pub fn checkout_index(
        &self,
        index: Option<&mut Index>,
        opts: Option<&mut CheckoutBuilder<'_>>,
    ) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Updates files in the index and working tree to match the content of the
    /// tree pointed at by the treeish.
    pub fn checkout_tree(
        &self,
        treeish: &Object,
        opts: Option<&mut CheckoutBuilder<'_>>,
    ) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Merges the given commit(s) into HEAD, writing the results into the
    /// working directory. Any changes are staged for commit and any conflicts
    /// are written to the index. Callers should inspect the repository's index
    /// after this completes, resolve any conflicts and prepare a commit.
    ///
    /// For compatibility with git, the repository is put into a merging state.
    /// Once the commit is done (or if the user wishes to abort), you should
    /// clear this state by calling [`cleanup_state()`][Repository::cleanup_state].
    pub fn merge(
        &self,
        annotated_commits: &[&AnnotatedCommit],
        merge_opts: Option<&mut MergeOptions>,
        checkout_opts: Option<&mut CheckoutBuilder<'_>>,
    ) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Merge two commits, producing an index that reflects the result of
    /// the merge. The index may be written as-is to the working directory or
    /// checked out. If the index is to be converted to a tree, the caller
    /// should resolve any conflicts that arose as part of the merge.
    pub fn merge_commits(
        &self,
        our_commit: &Commit,
        their_commit: &Commit,
        opts: Option<&MergeOptions>,
    ) -> Result<Index, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Merge two trees, producing an index that reflects the result of
    /// the merge. The index may be written as-is to the working directory or
    /// checked out. If the index is to be converted to a tree, the caller
    /// should resolve any conflicts that arose as part of the merge.
    pub fn merge_trees(
        &self,
        ancestor_tree: &Tree,
        our_tree: &Tree,
        their_tree: &Tree,
        opts: Option<&MergeOptions>,
    ) -> Result<Index, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Remove all the metadata associated with an ongoing command like merge,
    /// revert, cherry-pick, etc. For example: `MERGE_HEAD`, `MERGE_MSG`, etc.
    pub fn cleanup_state(&self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Analyzes the given branch(es) and determines the opportunities for
    /// merging them into the HEAD of the repository.
    pub fn merge_analysis(
        &self,
        their_heads: &[&AnnotatedCommit],
    ) -> Result<(crate::MergeAnalysis, crate::MergePreference), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Analyzes the given branch(es) and determines the opportunities for
    /// merging them into a reference.
    pub fn merge_analysis_for_ref(
        &self,
        our_ref: &Reference,
        their_heads: &[&AnnotatedCommit],
    ) -> Result<(crate::MergeAnalysis, crate::MergePreference), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Initializes a rebase operation to rebase the changes in `branch`
    /// relative to `upstream` onto another branch. To begin the rebase process,
    /// call `next()`.
    pub fn rebase(
        &self,
        branch: Option<&AnnotatedCommit>,
        upstream: Option<&AnnotatedCommit>,
        onto: Option<&AnnotatedCommit>,
        opts: Option<&mut crate::RebaseOptions<'_>>,
    ) -> Result<crate::Rebase, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Opens an existing rebase that was previously started by either an
    /// invocation of `rebase()` or by another client.
    pub fn open_rebase(
        &self,
        opts: Option<&mut crate::RebaseOptions<'_>>,
    ) -> Result<crate::Rebase, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Add a note for an object
    ///
    /// The `notes_ref` argument is the canonical name of the reference to use,
    /// defaulting to "refs/notes/commits". If `force` is specified then
    /// previous notes are overwritten.
    pub fn note(
        &self,
        author: &Signature,
        committer: &Signature,
        notes_ref: Option<&str>,
        oid: Oid,
        note: &str,
        force: bool,
    ) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the default notes reference for this repository
    pub fn note_default_ref(&self) -> Result<String, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Creates a new iterator for notes in this repository.
    ///
    /// The `notes_ref` argument is the canonical name of the reference to use,
    /// defaulting to "refs/notes/commits".
    ///
    /// The iterator returned yields pairs of (Oid, Oid) where the first element
    /// is the id of the note and the second id is the id the note is
    /// annotating.
    pub fn notes(&self, notes_ref: Option<&str>) -> Result<crate::Notes, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Read the note for an object.
    ///
    /// The `notes_ref` argument is the canonical name of the reference to use,
    /// defaulting to "refs/notes/commits".
    ///
    /// The id specified is the Oid of the git object to read the note from.
    pub fn find_note(&self, notes_ref: Option<&str>, id: Oid) -> Result<crate::Note, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Remove the note for an object.
    ///
    /// The `notes_ref` argument is the canonical name of the reference to use,
    /// defaulting to "refs/notes/commits".
    ///
    /// The id specified is the Oid of the git object to remove the note from.
    pub fn note_delete(
        &self,
        id: Oid,
        notes_ref: Option<&str>,
        author: &Signature,
        committer: &Signature,
    ) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a revwalk that can be used to traverse the commit graph.
    pub fn revwalk(&self) -> Result<crate::Revwalk, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the blame for a single file.
    pub fn blame_file(
        &self,
        path: &Path,
        opts: Option<&mut crate::BlameOptions>,
    ) -> Result<crate::Blame, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Find a merge base between two commits
    pub fn merge_base(&self, one: Oid, two: Oid) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Find a merge base given a list of commits
    ///
    /// This behaves similar to [`git merge-base`](https://git-scm.com/docs/git-merge-base#_discussion).
    /// Given three commits `a`, `b`, and `c`, `merge_base_many(&[a, b, c])`
    /// will compute a hypothetical commit `m`, which is a merge between `b`
    /// and `c`.
    ///
    /// For example, with the following topology:
    /// ```text
    ///        o---o---o---o---C
    ///       /
    ///      /   o---o---o---B
    ///     /   /
    /// ---2---1---o---o---o---A
    /// ```
    ///
    /// the result of `merge_base_many(&[a, b, c])` is 1. This is because the
    /// equivalent topology with a merge commit `m` between `b` and `c` would
    /// is:
    /// ```text
    ///        o---o---o---o---o
    ///       /                 \
    ///      /   o---o---o---o---M
    ///     /   /
    /// ---2---1---o---o---o---A
    /// ```
    ///
    /// and the result of `merge_base_many(&[a, m])` is 1.
    ///
    /// ---
    ///
    /// If you're looking to receive the common merge base between all the
    /// given commits, use [`Self::merge_base_octopus`].
    pub fn merge_base_many(&self, oids: &[Oid]) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Find a common merge base between all given a list of commits
    pub fn merge_base_octopus(&self, oids: &[Oid]) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Find all merge bases between two commits
    pub fn merge_bases(&self, one: Oid, two: Oid) -> Result<Vec<Oid>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Find all merge bases given a list of commits
    pub fn merge_bases_many(&self, oids: &[Oid]) -> Result<Vec<Oid>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Merge two files as they exist in the index, using the given common ancestor
    /// as the baseline.
    pub fn merge_file_from_index(
        &self,
        ancestor: &IndexEntry,
        ours: &IndexEntry,
        theirs: &IndexEntry,
        opts: Option<&mut crate::MergeFileOptions>,
    ) -> Result<crate::MergeFileResult, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Count the number of unique commits between two commit objects
    ///
    /// There is no need for branches containing the commits to have any
    /// upstream relationship, but it helps to think of one as a branch and the
    /// other as its upstream, the ahead and behind values will be what git
    /// would report for the branches.
    pub fn graph_ahead_behind(&self, local: Oid, upstream: Oid) -> Result<(usize, usize), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Determine if a commit is the descendant of another commit
    ///
    /// Note that a commit is not considered a descendant of itself, in contrast
    /// to `git merge-base --is-ancestor`.
    pub fn graph_descendant_of(&self, commit: Oid, ancestor: Oid) -> Result<bool, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Read the reflog for the given reference
    ///
    /// If there is no reflog file for the given reference yet, an empty reflog
    /// object will be returned.
    pub fn reflog(&self, name: &str) -> Result<crate::Reflog, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Delete the reflog for the given reference
    pub fn reflog_delete(&self, name: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Rename a reflog
    ///
    /// The reflog to be renamed is expected to already exist.
    pub fn reflog_rename(&self, old_name: &str, new_name: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Check if the given reference has a reflog.
    pub fn reference_has_log(&self, name: &str) -> Result<bool, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Ensure that the given reference has a reflog.
    pub fn reference_ensure_log(&self, name: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Describes a commit
    ///
    /// Performs a describe operation on the current commit and the worktree.
    /// After performing a describe on HEAD, a status is run and description is
    /// considered to be dirty if there are.
    pub fn describe(&self, opts: &crate::DescribeOptions) -> Result<crate::Describe, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Directly run a diff on two blobs.
    ///
    /// Compared to a file, a blob lacks some contextual information. As such, the
    /// `DiffFile` given to the callback will have some fake data; i.e. mode will be
    /// 0 and path will be `None`.
    ///
    /// `None` is allowed for either `old_blob` or `new_blob` and will be treated
    /// as an empty blob, with the oid set to zero in the `DiffFile`. Passing `None`
    /// for both blobs is a noop; no callbacks will be made at all.
    ///
    /// We do run a binary content check on the blob content and if either blob looks
    /// like binary data, the `DiffFile` binary attribute will be set to 1 and no call to
    /// the `hunk_cb` nor `line_cb` will be made (unless you set the `force_text`
    /// option).
    #[allow(clippy::too_many_arguments, reason = "mirror the git2 API")]
    pub fn diff_blobs(
        &self,
        old_blob: Option<&Blob>,
        old_as_path: Option<&str>,
        new_blob: Option<&Blob>,
        new_as_path: Option<&str>,
        opts: Option<&mut DiffOptions>,
        file_cb: Option<&mut crate::diff::FileCb<'_>>,
        binary_cb: Option<&mut crate::diff::BinaryCb<'_>>,
        hunk_cb: Option<&mut crate::diff::HunkCb<'_>>,
        line_cb: Option<&mut crate::diff::LineCb<'_>>,
    ) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a diff with the difference between two tree objects.
    ///
    /// This is equivalent to `git diff <old-tree> <new-tree>`
    ///
    /// The first tree will be used for the "`old_file`" side of the delta and the
    /// second tree will be used for the "`new_file`" side of the delta.  You can
    /// pass `None` to indicate an empty tree, although it is an error to pass
    /// `None` for both the `old_tree` and `new_tree`.
    pub fn diff_tree_to_tree(
        &self,
        old_tree: Option<&Tree>,
        new_tree: Option<&Tree>,
        opts: Option<&mut DiffOptions>,
    ) -> Result<Diff, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a diff between a tree and repository index.
    ///
    /// This is equivalent to `git diff --cached <treeish>` or if you pass
    /// the HEAD tree, then like `git diff --cached`.
    ///
    /// The tree you pass will be used for the "`old_file`" side of the delta, and
    /// the index will be used for the "`new_file`" side of the delta.
    ///
    /// If you pass `None` for the index, then the existing index of the `repo`
    /// will be used.  In this case, the index will be refreshed from disk
    /// (if it has changed) before the diff is generated.
    ///
    /// If the tree is `None`, then it is considered an empty tree.
    pub fn diff_tree_to_index(
        &self,
        old_tree: Option<&Tree>,
        index: Option<&Index>,
        opts: Option<&mut DiffOptions>,
    ) -> Result<Diff, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a diff between two index objects.
    ///
    /// The first index will be used for the "`old_file`" side of the delta, and
    /// the second index will be used for the "`new_file`" side of the delta.
    pub fn diff_index_to_index(
        &self,
        old_index: &Index,
        new_index: &Index,
        opts: Option<&mut DiffOptions>,
    ) -> Result<Diff, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a diff between the repository index and the workdir directory.
    ///
    /// This matches the `git diff` command.  See the note below on
    /// `tree_to_workdir` for a discussion of the difference between
    /// `git diff` and `git diff HEAD` and how to emulate a `git diff <treeish>`
    /// using this API.
    ///
    /// The index will be used for the "`old_file`" side of the delta, and the
    /// working directory will be used for the "`new_file`" side of the delta.
    ///
    /// If you pass `None` for the index, then the existing index of the `repo`
    /// will be used.  In this case, the index will be refreshed from disk
    /// (if it has changed) before the diff is generated.
    pub fn diff_index_to_workdir(
        &self,
        index: Option<&Index>,
        opts: Option<&mut DiffOptions>,
    ) -> Result<Diff, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a diff between a tree and the working directory.
    ///
    /// The tree you provide will be used for the "`old_file`" side of the delta,
    /// and the working directory will be used for the "`new_file`" side.
    ///
    /// This is not the same as `git diff <treeish>` or `git diff-index
    /// <treeish>`.  Those commands use information from the index, whereas this
    /// function strictly returns the differences between the tree and the files
    /// in the working directory, regardless of the state of the index.  Use
    /// `tree_to_workdir_with_index` to emulate those commands.
    ///
    /// To see difference between this and `tree_to_workdir_with_index`,
    /// consider the example of a staged file deletion where the file has then
    /// been put back into the working dir and further modified.  The
    /// tree-to-workdir diff for that file is 'modified', but `git diff` would
    /// show status 'deleted' since there is a staged delete.
    ///
    /// If `None` is passed for `tree`, then an empty tree is used.
    pub fn diff_tree_to_workdir(
        &self,
        old_tree: Option<&Tree>,
        opts: Option<&mut DiffOptions>,
    ) -> Result<Diff, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a diff between a tree and the working directory using index data
    /// to account for staged deletes, tracked files, etc.
    ///
    /// This emulates `git diff <tree>` by diffing the tree to the index and
    /// the index to the working directory and blending the results into a
    /// single diff that includes staged deleted, etc.
    pub fn diff_tree_to_workdir_with_index(
        &self,
        old_tree: Option<&Tree>,
        opts: Option<&mut DiffOptions>,
    ) -> Result<Diff, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a `PackBuilder`
    pub fn packbuilder<'cb>(&self) -> Result<crate::PackBuilder<'cb>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Save changes to the stash, optionally selecting paths via patterns.
    pub fn stash_save(&mut self, opts: Option<&mut crate::StashSaveOptions>) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Apply a single stashed state from the stash list.
    pub fn stash_apply(
        &mut self,
        index: usize,
        opts: Option<&mut crate::StashApplyOptions<'_>>,
    ) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Loop over all the stashed states and issue a callback for each one.
    ///
    /// Return `true` to continue iterating or `false` to stop.
    pub fn stash_foreach<C>(&mut self, callback: C) -> Result<(), Error>
    where
        C: FnMut(usize, &str, &Oid) -> bool,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Remove a single stashed state from the stash list.
    pub fn stash_drop(&mut self, index: usize) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Apply a single stashed state from the stash list and remove it from the list if successful.
    pub fn stash_pop(
        &mut self,
        index: usize,
        opts: Option<&mut crate::StashApplyOptions<'_>>,
    ) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Add ignore rules for a repository.
    ///
    /// The format of the rules is the same one of the .gitignore file.
    pub fn add_ignore_rule(&self, rules: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Clear ignore rules that were explicitly added.
    pub fn clear_ignore_rules(&self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Test if the ignore rules apply to a given path.
    pub fn is_path_ignored<P: AsRef<Path>>(&self, path: P) -> Result<bool, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Perform a cherrypick
    pub fn cherrypick(
        &self,
        commit: &Commit,
        options: Option<&mut crate::CherrypickOptions<'_>>,
    ) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create an index of uncommitted changes, representing the result of
    /// cherry-picking.
    pub fn cherrypick_commit(
        &self,
        cherrypick_commit: &Commit,
        our_commit: &Commit,
        mainline: u32,
        options: Option<&MergeOptions>,
    ) -> Result<Index, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Find the remote name of a remote-tracking branch
    pub fn branch_remote_name(&self, refname: &str) -> Result<BString, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Retrieves the name of the reference supporting the remote tracking branch,
    /// given the name of a local branch reference.
    pub fn branch_upstream_name(&self, refname: &str) -> Result<BString, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Retrieve the name of the upstream remote of a local branch.
    ///
    /// `refname` must be in the form `refs/heads/{branch_name}`
    pub fn branch_upstream_remote(&self, refname: &str) -> Result<BString, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Retrieve the upstream merge of a local branch,
    /// configured in "branch.*.merge"
    ///
    /// `refname` must be in the form `refs/heads/{branch_name}`
    pub fn branch_upstream_merge(&self, refname: &str) -> Result<BString, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Apply a Diff to the given repo, making changes directly in the working directory, the index, or both.
    pub fn apply(
        &self,
        diff: &Diff,
        location: crate::ApplyLocation,
        options: Option<&mut crate::ApplyOptions<'_>>,
    ) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Apply a Diff to the provided tree, and return the resulting Index.
    pub fn apply_to_tree(
        &self,
        tree: &Tree,
        diff: &Diff,
        options: Option<&mut crate::ApplyOptions<'_>>,
    ) -> Result<Index, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Reverts the given commit, producing changes in the index and working directory.
    pub fn revert(
        &self,
        commit: &Commit,
        options: Option<&mut crate::RevertOptions<'_>>,
    ) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Reverts the given commit against the given "our" commit,
    /// producing an index that reflects the result of the revert.
    pub fn revert_commit(
        &self,
        revert_commit: &Commit,
        our_commit: &Commit,
        mainline: u32,
        options: Option<&MergeOptions>,
    ) -> Result<Index, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Lists all the worktrees for the repository
    pub fn worktrees(&self) -> Result<Vec<BString>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Opens a worktree by name for the given repository
    ///
    /// This can open any worktree that the worktrees method returns.
    pub fn find_worktree(&self, name: &str) -> Result<Worktree, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Creates a new worktree for the repository
    pub fn worktree(
        &self,
        name: &str,
        path: &Path,
        opts: Option<&crate::WorktreeAddOptions>,
    ) -> Result<Worktree, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new transaction
    pub fn transaction(&self) -> Result<crate::Transaction, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Gets this repository's mailmap.
    pub fn mailmap(&self) -> Result<crate::Mailmap, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    ///  If a merge is in progress, invoke 'callback' for each commit ID in the
    ///  `MERGE_HEAD` file.
    pub fn mergehead_foreach<C>(&mut self, callback: C) -> Result<(), Error>
    where
        C: FnMut(&Oid) -> bool,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Invoke 'callback' for each entry in the given `FETCH_HEAD` file.
    ///
    /// `callback` will be called with with following arguments:
    ///
    /// - `&str`: the reference name
    /// - `&crate::BStr`: the remote URL
    /// - `&Oid`: the reference target OID
    /// - `bool`: was the reference the result of a merge
    pub fn fetchhead_foreach<C>(&self, callback: C) -> Result<(), Error>
    where
        C: FnMut(&str, &crate::BStr, &Oid, bool) -> bool,
    {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Options which can be used to configure how a repository is initialized
#[derive(Default)]
pub struct RepositoryInitOptions {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl RepositoryInitOptions {
    #[cfg(feature = "unstable-todo")]
    /// Creates a default set of initialization options.
    ///
    /// By default this will set flags for creating all necessary directories
    /// and initializing a directory from the user-configured templates path.
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a bare repository with no working directory.
    ///
    /// Defaults to false.
    pub fn bare(&mut self, bare: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Return an error if the repository path appears to already be a git
    /// repository.
    ///
    /// Defaults to false.
    pub fn no_reinit(&mut self, enabled: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Normally a '/.git/' will be appended to the repo path for non-bare repos
    /// (if it is not already there), but passing this flag prevents that
    /// behavior.
    ///
    /// Defaults to false.
    pub fn no_dotgit_dir(&mut self, enabled: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Make the repo path (and workdir path) as needed. The ".git" directory
    /// will always be created regardless of this flag.
    ///
    /// Defaults to true.
    pub fn mkdir(&mut self, enabled: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Recursively make all components of the repo and workdir path as
    /// necessary.
    ///
    /// Defaults to true.
    pub fn mkpath(&mut self, enabled: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set to one of the `RepositoryInit` constants, or a custom value.
    pub fn mode(&mut self, mode: crate::RepositoryInitMode) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Enable or disable using external templates.
    ///
    /// If enabled, then the `template_path` option will be queried first, then
    /// `init.templatedir` from the global config, and finally
    /// `/usr/share/git-core-templates` will be used (if it exists).
    ///
    /// Defaults to true.
    pub fn external_template(&mut self, enabled: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The path to the working directory.
    ///
    /// If this is a relative path it will be evaluated relative to the repo
    /// path. If this is not the "natural" working directory, a .git gitlink
    /// file will be created here linking to the repo path.
    pub fn workdir_path(&mut self, path: &Path) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// If set, this will be used to initialize the "description" file in the
    /// repository instead of using the template content.
    pub fn description(&mut self, desc: &str) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// When the `external_template` option is set, this is the first location
    /// to check for the template directory.
    ///
    /// If this is not configured, then the default locations will be searched
    /// instead.
    pub fn template_path(&mut self, path: &Path) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The name of the head to point HEAD at.
    ///
    /// If not configured, this will be taken from your git configuration.
    /// If this begins with `refs/` it will be used verbatim;
    /// otherwise `refs/heads/` will be prefixed
    pub fn initial_head(&mut self, head: &str) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// If set, then after the rest of the repository initialization is
    /// completed an `origin` remote will be added pointing to this URL.
    pub fn origin_url(&mut self, url: &str) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the object format (hash algorithm) for the repository.
    ///
    /// The default is [`ObjectFormat::Sha1`].
    /// Setting this to [`ObjectFormat::Sha256`] (requires `unstable-sha256`)
    /// will create a repository that uses SHA256 object IDs.
    pub fn object_format(&mut self, format: ObjectFormat) -> &mut Self {
        todo!()
    }
}

fn resolve_repository(path: &Path) -> std::io::Result<Repository> {
    let path = std::path::absolute(path)?;
    let dot_git = path.join(".git");
    let candidate = if std::fs::metadata(&path)?.is_dir() && dot_git.try_exists()? {
        dot_git
    } else {
        path
    };

    // A gitfile can point outside the worktree, so take the parent of the
    // `.git` marker before resolving its target.
    let workdir = if candidate.ends_with(".git") {
        candidate.parent().map(Path::to_owned)
    } else {
        None
    };

    let git_dir = if std::fs::metadata(&candidate)?.is_dir() {
        candidate
    } else {
        let target = read_path_file(&candidate, b"gitdir: ")?;
        if !std::fs::metadata(&target)?.is_dir() {
            return Err(invalid_metadata(&target));
        }
        target
    };

    let common_dir = resolve_common_dir(&git_dir)?;
    Ok(Repository {
        git_dir,
        common_dir,
        workdir,
    })
}

fn resolve_common_dir(git_dir: &Path) -> std::io::Result<Option<std::path::PathBuf>> {
    let marker = git_dir.join("commondir");
    if !marker.try_exists()? {
        return Ok(None);
    }

    // Linked worktrees typically use `../..` relative to their private Git directory.
    let common_dir = read_path_file(&marker, b"")?.canonicalize()?;
    if !std::fs::metadata(&common_dir)?.is_dir() {
        return Err(invalid_metadata(&marker));
    }

    Ok((common_dir != git_dir).then_some(common_dir))
}

fn read_path_file(path: &Path, prefix: &[u8]) -> std::io::Result<std::path::PathBuf> {
    // Use the 1 MiB gitfile limit from `git` to bound allocations when probing arbitrary files.
    const MAX_PATH_FILE_SIZE: u64 = 1 << 20;

    let metadata = std::fs::metadata(path)?;
    if !metadata.is_file() || metadata.len() > MAX_PATH_FILE_SIZE {
        return Err(invalid_metadata(path));
    }

    let mut data = Vec::new();
    std::fs::File::open(path)?
        // Read one extra byte to detect growth past the limit since the metadata check.
        .take(MAX_PATH_FILE_SIZE + 1)
        .read_to_end(&mut data)?;
    if data.len() as u64 > MAX_PATH_FILE_SIZE {
        return Err(invalid_metadata(path));
    }

    let target = data
        .trim_end_with(|ch| matches!(ch, '\r' | '\n'))
        .strip_prefix(prefix)
        .filter(|target| !target.is_empty())
        .ok_or_else(|| invalid_metadata(path))?;
    let target = target.to_path().map_err(|_| invalid_metadata(path))?;

    let parent = path.parent().ok_or_else(|| invalid_metadata(path))?;
    Ok(parent.join(target))
}

fn invalid_metadata(path: &Path) -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        format!("invalid repository metadata at {}", path.display()),
    )
}

fn open_error(path: &Path, err: std::io::Error) -> Error {
    let (code, class) = match err.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory => {
            (crate::ErrorCode::NotFound, crate::ErrorClass::Repository)
        }
        std::io::ErrorKind::InvalidData | std::io::ErrorKind::InvalidInput => {
            (crate::ErrorCode::Invalid, crate::ErrorClass::Repository)
        }
        _ => (crate::ErrorCode::GenericError, crate::ErrorClass::Os),
    };
    Error::new(
        code,
        class,
        format!("cannot open repository at {}: {err}", path.display()),
    )
}
