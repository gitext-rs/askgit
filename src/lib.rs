//! > Have `git` do everything

#![cfg_attr(
    feature = "unstable-todo",
    doc = r#"
The API under `unstable-todo` is based on git2 0.21.0. Its documentation describes the intended behavior. Stub methods panic when called.

## Creating a `Repository`

The `Repository` is the source from which almost all other objects in askgit
are spawned. A repository can be created through opening, initializing, or
cloning.

### Initializing a new repository

The `init` method will create a new repository, assuming one does not
already exist.

```no_run
use askgit::Repository;

let repo = match Repository::init("/path/to/a/repo") {
    Ok(repo) => repo,
    Err(e) => panic!("failed to init: {}", e),
};
```

### Opening an existing repository

```no_run
use askgit::Repository;

let repo = match Repository::open("/path/to/a/repo", askgit::RepositoryOpenFlags::empty(), &[] as &[&std::ffi::OsStr]) {
    Ok(repo) => repo,
    Err(e) => panic!("failed to open: {}", e),
};
```

### Cloning an existing repository

```no_run
use askgit::Repository;

let url = "https://github.com/alexcrichton/git2-rs";
let repo = match Repository::clone(url, "/path/to/a/repo") {
    Ok(repo) => repo,
    Err(e) => panic!("failed to clone: {}", e),
};
```

To clone using SSH, refer to [RepoBuilder](./build/struct.RepoBuilder.html).

"#
)]
#![cfg_attr(
    feature = "unstable-todo",
    allow(
        unnameable_types,
        unused_variables,
        clippy::todo,
        reason = "unimplemented git2 API placeholders"
    )
)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(clippy::print_stderr)]
#![warn(clippy::print_stdout)]

mod apply;
mod attr;
mod blame;
mod blob;
mod branch;
pub mod build;
pub mod cert;
mod cherrypick;
mod commit;
mod config;
mod cred;
mod describe;
mod diff;
mod email;
mod error;
mod git_bin;
mod index;
mod indexer;
mod mailmap;
mod merge;
mod message;
mod note;
mod object;
mod odb;
mod oid;
mod packbuilder;
mod patch;
mod pathspec;
mod proxy_options;
mod push_update;
mod rebase;
mod refdb;
mod reference;
mod reflog;
mod refspec;
mod remote;
mod remote_callbacks;
mod repo;
mod revert;
mod revspec;
mod revwalk;
mod signature;
mod stash;
mod status;
mod submodule;
mod tag;
mod time;
mod transaction;
mod tree;
mod treebuilder;
mod worktree;

#[cfg(feature = "unstable-todo")]
use bitflags::bitflags;
#[cfg(feature = "unstable-todo")]
use std::fmt;

#[cfg(feature = "unstable-todo")]
pub use crate::apply::ApplyLocation;
#[cfg(feature = "unstable-todo")]
pub use crate::apply::ApplyOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::attr::AttrValue;
#[cfg(feature = "unstable-todo")]
pub use crate::blame::Blame;
#[cfg(feature = "unstable-todo")]
pub use crate::blame::BlameHunk;
#[cfg(feature = "unstable-todo")]
pub use crate::blame::BlameIter;
#[cfg(feature = "unstable-todo")]
pub use crate::blame::BlameOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::blob::Blob;
#[cfg(feature = "unstable-todo")]
pub use crate::blob::BlobWriter;
#[cfg(feature = "unstable-todo")]
pub use crate::branch::Branch;
#[cfg(feature = "unstable-todo")]
pub use crate::branch::Branches;
#[cfg(feature = "unstable-todo")]
pub use crate::cherrypick::CherrypickOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::commit::Commit;
#[cfg(feature = "unstable-todo")]
pub use crate::commit::Parents;
#[cfg(feature = "unstable-todo")]
pub use crate::config::Config;
#[cfg(feature = "unstable-todo")]
pub use crate::config::ConfigEntries;
#[cfg(feature = "unstable-todo")]
pub use crate::config::ConfigEntry;
#[cfg(feature = "unstable-todo")]
pub use crate::cred::Cred;
#[cfg(feature = "unstable-todo")]
pub use crate::cred::CredentialHelper;
#[cfg(feature = "unstable-todo")]
pub use crate::describe::Describe;
#[cfg(feature = "unstable-todo")]
pub use crate::describe::DescribeFormatOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::describe::DescribeOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::diff::Deltas;
#[cfg(feature = "unstable-todo")]
pub use crate::diff::Diff;
#[cfg(feature = "unstable-todo")]
pub use crate::diff::DiffBinary;
#[cfg(feature = "unstable-todo")]
pub use crate::diff::DiffBinaryFile;
#[cfg(feature = "unstable-todo")]
pub use crate::diff::DiffBinaryKind;
#[cfg(feature = "unstable-todo")]
pub use crate::diff::DiffDelta;
#[cfg(feature = "unstable-todo")]
pub use crate::diff::DiffFile;
#[cfg(feature = "unstable-todo")]
pub use crate::diff::DiffFindOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::diff::DiffHunk;
#[cfg(feature = "unstable-todo")]
pub use crate::diff::DiffLine;
#[cfg(feature = "unstable-todo")]
pub use crate::diff::DiffLineType;
#[cfg(feature = "unstable-todo")]
pub use crate::diff::DiffOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::diff::DiffPatchidOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::diff::DiffStats;
#[cfg(feature = "unstable-todo")]
pub use crate::email::Email;
#[cfg(feature = "unstable-todo")]
pub use crate::email::EmailCreateOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::error::Error;
pub use crate::git_bin::GitBin;
#[cfg(feature = "unstable-todo")]
pub use crate::index::Index;
#[cfg(feature = "unstable-todo")]
pub use crate::index::IndexConflict;
#[cfg(feature = "unstable-todo")]
pub use crate::index::IndexConflicts;
#[cfg(feature = "unstable-todo")]
pub use crate::index::IndexEntries;
#[cfg(feature = "unstable-todo")]
pub use crate::index::IndexEntry;
#[cfg(feature = "unstable-todo")]
pub use crate::index::IndexMatchedPath;
#[cfg(feature = "unstable-todo")]
pub use crate::indexer::Indexer;
#[cfg(feature = "unstable-todo")]
pub use crate::indexer::IndexerProgress;
#[cfg(feature = "unstable-todo")]
pub use crate::indexer::Progress;
#[cfg(feature = "unstable-todo")]
pub use crate::mailmap::Mailmap;
#[cfg(feature = "unstable-todo")]
pub use crate::merge::AnnotatedCommit;
#[cfg(feature = "unstable-todo")]
pub use crate::merge::MergeFileInput;
#[cfg(feature = "unstable-todo")]
pub use crate::merge::MergeFileOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::merge::MergeFileResult;
#[cfg(feature = "unstable-todo")]
pub use crate::merge::MergeOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::merge::merge_file;
#[cfg(feature = "unstable-todo")]
pub use crate::message::DEFAULT_COMMENT_CHAR;
#[cfg(feature = "unstable-todo")]
pub use crate::message::MessageTrailersBytes;
#[cfg(feature = "unstable-todo")]
pub use crate::message::MessageTrailersBytesIterator;
#[cfg(feature = "unstable-todo")]
pub use crate::message::MessageTrailersStrs;
#[cfg(feature = "unstable-todo")]
pub use crate::message::MessageTrailersStrsIterator;
#[cfg(feature = "unstable-todo")]
pub use crate::message::message_prettify;
#[cfg(feature = "unstable-todo")]
pub use crate::message::message_trailers_bytes;
#[cfg(feature = "unstable-todo")]
pub use crate::message::message_trailers_strs;
#[cfg(feature = "unstable-todo")]
pub use crate::note::Note;
#[cfg(feature = "unstable-todo")]
pub use crate::note::Notes;
#[cfg(feature = "unstable-todo")]
pub use crate::object::Object;
#[cfg(feature = "unstable-todo")]
pub use crate::odb::Odb;
#[cfg(feature = "unstable-todo")]
pub use crate::odb::OdbObject;
#[cfg(feature = "unstable-todo")]
pub use crate::odb::OdbPackwriter;
#[cfg(feature = "unstable-todo")]
pub use crate::odb::OdbReader;
#[cfg(feature = "unstable-todo")]
pub use crate::odb::OdbWriter;
#[cfg(feature = "unstable-todo")]
pub use crate::oid::ObjectFormat;
#[cfg(feature = "unstable-todo")]
pub use crate::oid::Oid;
#[cfg(feature = "unstable-todo")]
pub use crate::packbuilder::PackBuilder;
#[cfg(feature = "unstable-todo")]
pub use crate::packbuilder::PackBuilderStage;
#[cfg(feature = "unstable-todo")]
pub use crate::patch::Patch;
#[cfg(feature = "unstable-todo")]
pub use crate::pathspec::Pathspec;
#[cfg(feature = "unstable-todo")]
pub use crate::pathspec::PathspecDiffEntries;
#[cfg(feature = "unstable-todo")]
pub use crate::pathspec::PathspecEntries;
#[cfg(feature = "unstable-todo")]
pub use crate::pathspec::PathspecFailedEntries;
#[cfg(feature = "unstable-todo")]
pub use crate::pathspec::PathspecMatchList;
#[cfg(feature = "unstable-todo")]
pub use crate::proxy_options::ProxyOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::push_update::PushUpdate;
#[cfg(feature = "unstable-todo")]
pub use crate::rebase::Rebase;
#[cfg(feature = "unstable-todo")]
pub use crate::rebase::RebaseOperation;
#[cfg(feature = "unstable-todo")]
pub use crate::rebase::RebaseOperationType;
#[cfg(feature = "unstable-todo")]
pub use crate::rebase::RebaseOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::refdb::Refdb;
#[cfg(feature = "unstable-todo")]
pub use crate::reference::Reference;
#[cfg(feature = "unstable-todo")]
pub use crate::reference::ReferenceNames;
#[cfg(feature = "unstable-todo")]
pub use crate::reference::References;
#[cfg(feature = "unstable-todo")]
pub use crate::reflog::Reflog;
#[cfg(feature = "unstable-todo")]
pub use crate::reflog::ReflogEntry;
#[cfg(feature = "unstable-todo")]
pub use crate::reflog::ReflogIter;
#[cfg(feature = "unstable-todo")]
pub use crate::refspec::Refspec;
#[cfg(feature = "unstable-todo")]
pub use crate::remote::FetchOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::remote::PushOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::remote::Refspecs;
#[cfg(feature = "unstable-todo")]
pub use crate::remote::Remote;
#[cfg(feature = "unstable-todo")]
pub use crate::remote::RemoteConnection;
#[cfg(feature = "unstable-todo")]
pub use crate::remote::RemoteHead;
#[cfg(feature = "unstable-todo")]
pub use crate::remote::RemoteRedirect;
#[cfg(feature = "unstable-todo")]
pub use crate::remote_callbacks::CertificateCheckStatus;
#[cfg(feature = "unstable-todo")]
pub use crate::remote_callbacks::Credentials;
#[cfg(feature = "unstable-todo")]
pub use crate::remote_callbacks::RemoteCallbacks;
#[cfg(feature = "unstable-todo")]
pub use crate::remote_callbacks::TransportMessage;
#[cfg(feature = "unstable-todo")]
pub use crate::remote_callbacks::UpdateTips;
#[cfg(feature = "unstable-todo")]
pub use crate::repo::Repository;
#[cfg(feature = "unstable-todo")]
pub use crate::repo::RepositoryInitOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::revert::RevertOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::revspec::Revspec;
#[cfg(feature = "unstable-todo")]
pub use crate::revwalk::Revwalk;
#[cfg(feature = "unstable-todo")]
pub use crate::signature::Signature;
#[cfg(feature = "unstable-todo")]
pub use crate::stash::StashApplyOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::stash::StashApplyProgressCb;
#[cfg(feature = "unstable-todo")]
pub use crate::stash::StashCb;
#[cfg(feature = "unstable-todo")]
pub use crate::stash::StashSaveOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::status::StatusEntry;
#[cfg(feature = "unstable-todo")]
pub use crate::status::StatusIter;
#[cfg(feature = "unstable-todo")]
pub use crate::status::StatusOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::status::StatusShow;
#[cfg(feature = "unstable-todo")]
pub use crate::status::Statuses;
#[cfg(feature = "unstable-todo")]
pub use crate::submodule::Submodule;
#[cfg(feature = "unstable-todo")]
pub use crate::submodule::SubmoduleUpdateOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::tag::Tag;
#[cfg(feature = "unstable-todo")]
pub use crate::time::IndexTime;
#[cfg(feature = "unstable-todo")]
pub use crate::time::Time;
#[cfg(feature = "unstable-todo")]
pub use crate::transaction::Transaction;
#[cfg(feature = "unstable-todo")]
pub use crate::tree::Tree;
#[cfg(feature = "unstable-todo")]
pub use crate::tree::TreeEntry;
#[cfg(feature = "unstable-todo")]
pub use crate::tree::TreeIter;
#[cfg(feature = "unstable-todo")]
pub use crate::tree::TreeWalkMode;
#[cfg(feature = "unstable-todo")]
pub use crate::tree::TreeWalkResult;
#[cfg(feature = "unstable-todo")]
pub use crate::treebuilder::TreeBuilder;
#[cfg(feature = "unstable-todo")]
pub use crate::worktree::Worktree;
#[cfg(feature = "unstable-todo")]
pub use crate::worktree::WorktreeAddOptions;
#[cfg(feature = "unstable-todo")]
pub use crate::worktree::WorktreeLockStatus;
#[cfg(feature = "unstable-todo")]
pub use crate::worktree::WorktreePruneOptions;
#[cfg(feature = "unstable-todo")]
pub use bstr::BStr;
#[cfg(feature = "unstable-todo")]
pub use bstr::BString;

#[cfg(feature = "unstable-todo")]
macro_rules! is_bit_set {
    ($name:ident, $flag:expr) => {
        #[doc = concat!("Check if the ", stringify!($flag), " is set.")]
        pub fn $name(&self) -> bool {
            todo!()
        }
    };
}

#[cfg(feature = "unstable-todo")]
/// An enumeration of possible errors that can happen when working with a git
/// repository.
// Note: We omit a few native error codes, as they are unlikely to be propagated
// to the library user. Currently:
//
// * GIT_EPASSTHROUGH
// * GIT_ITEROVER
// * GIT_RETRY
#[derive(PartialEq, Eq, Clone, Debug, Copy)]
pub enum ErrorCode {
    /// Generic error
    GenericError,
    /// Requested object could not be found
    NotFound,
    /// Object exists preventing operation
    Exists,
    /// More than one object matches
    Ambiguous,
    /// Output buffer too short to hold data
    BufSize,
    /// User-generated error
    User,
    /// Operation not allowed on bare repository
    BareRepo,
    /// HEAD refers to branch with no commits
    UnbornBranch,
    /// Merge in progress prevented operation
    Unmerged,
    /// Reference was not fast-forwardable
    NotFastForward,
    /// Name/ref spec was not in a valid format
    InvalidSpec,
    /// Checkout conflicts prevented operation
    Conflict,
    /// Lock file prevented operation
    Locked,
    /// Reference value does not match expected
    Modified,
    /// Authentication error
    Auth,
    /// Server certificate is invalid
    Certificate,
    /// Patch/merge has already been applied
    Applied,
    /// The requested peel operation is not possible
    Peel,
    /// Unexpected EOF
    Eof,
    /// Invalid operation or input
    Invalid,
    /// Uncommitted changes in index prevented operation
    Uncommitted,
    /// Operation was not valid for a directory
    Directory,
    /// A merge conflict exists and cannot continue
    MergeConflict,
    /// Hashsum mismatch in object
    HashsumMismatch,
    /// Unsaved changes in the index would be overwritten
    IndexDirty,
    /// Patch application failed
    ApplyFail,
    /// The object is not owned by the current user
    Owner,
    /// Timeout
    Timeout,
}

#[cfg(feature = "unstable-todo")]
/// An enumeration of possible categories of things that can have
/// errors when working with a git repository.
#[derive(PartialEq, Eq, Clone, Debug, Copy)]
pub enum ErrorClass {
    /// Uncategorized
    None,
    /// Out of memory or insufficient allocated space
    NoMemory,
    /// Syscall or standard system library error
    Os,
    /// Invalid input
    Invalid,
    /// Error resolving or manipulating a reference
    Reference,
    /// `ZLib` failure
    Zlib,
    /// Bad repository state
    Repository,
    /// Bad configuration
    Config,
    /// Regex failure
    Regex,
    /// Bad object
    Odb,
    /// Invalid index data
    Index,
    /// Error creating or obtaining an object
    Object,
    /// Network error
    Net,
    /// Error manipulating a tag
    Tag,
    /// Invalid value in tree
    Tree,
    /// Hashing or packing error
    Indexer,
    /// Error from SSL
    Ssl,
    /// Error involving submodules
    Submodule,
    /// Threading error
    Thread,
    /// Error manipulating a stash
    Stash,
    /// Checkout failure
    Checkout,
    /// Invalid `FETCH_HEAD`
    FetchHead,
    /// Merge failure
    Merge,
    /// SSH failure
    Ssh,
    /// Error manipulating filters
    Filter,
    /// Error reverting commit
    Revert,
    /// Error from a user callback
    Callback,
    /// Error cherry-picking commit
    CherryPick,
    /// Can't describe object
    Describe,
    /// Error during rebase
    Rebase,
    /// Filesystem-related error
    Filesystem,
    /// Invalid patch data
    Patch,
    /// Error involving worktrees
    Worktree,
    /// Hash library error or SHA-1 collision
    Sha1,
    /// HTTP error
    Http,
}

#[cfg(feature = "unstable-todo")]
/// A listing of the possible states that a repository can be in.
#[derive(PartialEq, Eq, Clone, Debug, Copy)]
pub enum RepositoryState {
    /// No operation is currently in progress
    Clean,
    /// A merge is currently in progress
    Merge,
    /// A revert is currently in progress
    Revert,
    /// A revert of multiple commits is currently in progress
    RevertSequence,
    /// A cherry pick is currently in progress
    CherryPick,
    /// A cherry pick of multiple commits is currently in progress
    CherryPickSequence,
    /// A bisect is currently in progress
    Bisect,
    /// A rebase is currently in progress
    Rebase,
    /// An interactive rebase is currently in progress
    RebaseInteractive,
    /// A rebase with a merge conflict is currently in progress
    RebaseMerge,
    /// An apply operation is currently in progress
    ApplyMailbox,
    /// A rebase or apply operation is currently in progress
    ApplyMailboxOrRebase,
}

#[cfg(feature = "unstable-todo")]
/// An enumeration of the possible directions for a remote.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Data will be fetched (read) from this remote.
    Fetch,
    /// Data will be pushed (written) to this remote.
    Push,
}

#[cfg(feature = "unstable-todo")]
/// An enumeration of the operations that can be performed for the `reset`
/// method on a `Repository`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ResetType {
    /// Move the head to the given commit.
    Soft,
    /// Soft plus reset the index to the commit.
    Mixed,
    /// Mixed plus changes in the working tree are discarded.
    Hard,
}

#[cfg(feature = "unstable-todo")]
/// An enumeration all possible kinds objects may have.
#[derive(PartialEq, Eq, Copy, Clone, Debug)]
pub enum ObjectType {
    /// Any kind of git object
    Any,
    /// An object which corresponds to a git commit
    Commit,
    /// An object which corresponds to a git tree
    Tree,
    /// An object which corresponds to a git blob
    Blob,
    /// An object which corresponds to a git tag
    Tag,
}

#[cfg(feature = "unstable-todo")]
impl ObjectType {
    #[cfg(feature = "unstable-todo")]
    /// Convert an object type to its string representation.
    pub fn str(&self) -> &'static str {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Determine if the given `git_object_t` is a valid loose object type.
    pub fn is_loose(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Convert a string object type representation to its object type.
    #[allow(clippy::should_implement_trait, reason = "mirror the git2 API")]
    pub fn from_str(s: &str) -> Option<Self> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl fmt::Display for ObjectType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// An enumeration of all possible kinds of references.
#[derive(PartialEq, Eq, Copy, Clone, Debug)]
pub enum ReferenceType {
    /// A reference which points at an object id.
    Direct,

    /// A reference which points at another reference.
    Symbolic,
}

#[cfg(feature = "unstable-todo")]
impl ReferenceType {
    #[cfg(feature = "unstable-todo")]
    /// Convert an object type to its string representation.
    pub fn str(&self) -> &'static str {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl fmt::Display for ReferenceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// An enumeration for the possible types of branches
#[derive(PartialEq, Eq, Debug, Copy, Clone)]
pub enum BranchType {
    /// A local branch not on a remote.
    Local,
    /// A branch for a remote.
    Remote,
}

#[cfg(feature = "unstable-todo")]
/// An enumeration of the possible priority levels of a config file.
///
/// The levels corresponding to the escalation logic (higher to lower) when
/// searching for config entries.
#[derive(PartialEq, Eq, Debug, Copy, Clone)]
pub enum ConfigLevel {
    /// System-wide on Windows, for compatibility with portable git
    ProgramData = 1,
    /// System-wide configuration file, e.g. /etc/gitconfig
    System,
    /// XDG-compatible configuration file, e.g. ~/.config/git/config
    XDG,
    /// User-specific configuration, e.g. ~/.gitconfig
    Global,
    /// Repository specific config, e.g. $PWD/.git/config
    Local,
    ///  Worktree specific configuration file, e.g. $`GIT_DIR/config.worktree`
    Worktree,
    /// Application specific configuration file
    App,
    /// Highest level available
    Highest = -1,
}

#[cfg(feature = "unstable-todo")]
/// Merge file favor options for `MergeOptions` instruct the file-level
/// merging functionality how to deal with conflicting regions of the files.
#[derive(PartialEq, Eq, Debug, Copy, Clone)]
pub enum FileFavor {
    /// When a region of a file is changed in both branches, a conflict will be
    /// recorded in the index so that `git_checkout` can produce a merge file with
    /// conflict markers in the working directory. This is the default.
    Normal,
    /// When a region of a file is changed in both branches, the file created
    /// in the index will contain the "ours" side of any conflicting region.
    /// The index will not record a conflict.
    Ours,
    /// When a region of a file is changed in both branches, the file created
    /// in the index will contain the "theirs" side of any conflicting region.
    /// The index will not record a conflict.
    Theirs,
    /// When a region of a file is changed in both branches, the file created
    /// in the index will contain each unique line from each side, which has
    /// the result of combining both files. The index will not record a conflict.
    Union,
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Orderings that may be specified for Revwalk iteration.
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct Sort: u32 {
        /// Sort the repository contents in no particular ordering.
        ///
        /// This sorting is arbitrary, implementation-specific, and subject to
        /// change at any time. This is the default sorting for new walkers.
        const NONE = 0;

        /// Sort the repository contents in topological order (children before
        /// parents).
        ///
        /// This sorting mode can be combined with time sorting.
        const TOPOLOGICAL = 1;

        /// Sort the repository contents by commit time.
        ///
        /// This sorting mode can be combined with topological sorting.
        const TIME = 1 << 1;

        /// Iterate through the repository contents in reverse order.
        ///
        /// This sorting mode can be combined with any others.
        const REVERSE = 1 << 2;
    }
}

#[cfg(feature = "unstable-todo")]
impl Sort {
    is_bit_set!(is_none, Sort::NONE);

    is_bit_set!(is_topological, Sort::TOPOLOGICAL);

    is_bit_set!(is_time, Sort::TIME);

    is_bit_set!(is_reverse, Sort::REVERSE);
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Types of credentials that can be requested by a credential callback.
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct CredentialType: u32 {
        const USER_PASS_PLAINTEXT = 1;
        const SSH_KEY = 1 << 1;
        const SSH_MEMORY = 1 << 6;
        const SSH_CUSTOM = 1 << 2;
        const DEFAULT = 1 << 3;
        const SSH_INTERACTIVE = 1 << 4;
        const USERNAME = 1 << 5;
    }
}

#[cfg(feature = "unstable-todo")]
impl CredentialType {
    is_bit_set!(is_user_pass_plaintext, CredentialType::USER_PASS_PLAINTEXT);

    is_bit_set!(is_ssh_key, CredentialType::SSH_KEY);

    is_bit_set!(is_ssh_memory, CredentialType::SSH_MEMORY);

    is_bit_set!(is_ssh_custom, CredentialType::SSH_CUSTOM);

    is_bit_set!(is_default, CredentialType::DEFAULT);

    is_bit_set!(is_ssh_interactive, CredentialType::SSH_INTERACTIVE);

    is_bit_set!(is_username, CredentialType::USERNAME);
}

#[cfg(feature = "unstable-todo")]
impl Default for CredentialType {
    fn default() -> Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Flags for the `flags` field of an IndexEntry.
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct IndexEntryFlag: u16 {
        /// Set when the `extended_flags` field is valid.
        const EXTENDED = 1 << 14;
        /// "Assume valid" flag
        const VALID = 1 << 15;
    }
}

#[cfg(feature = "unstable-todo")]
impl IndexEntryFlag {
    is_bit_set!(is_extended, IndexEntryFlag::EXTENDED);

    is_bit_set!(is_valid, IndexEntryFlag::VALID);
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Flags for the `extended_flags` field of an IndexEntry.
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct IndexEntryExtendedFlag: u16 {
        /// An "intent to add" entry from "git add -N"
        const INTENT_TO_ADD = 1 << 13;
        /// Skip the associated worktree file, for sparse checkouts
        const SKIP_WORKTREE = 1 << 14;

        const UPTODATE = 1 << 2;
    }
}

#[cfg(feature = "unstable-todo")]
impl IndexEntryExtendedFlag {
    is_bit_set!(is_intent_to_add, IndexEntryExtendedFlag::INTENT_TO_ADD);

    is_bit_set!(is_skip_worktree, IndexEntryExtendedFlag::SKIP_WORKTREE);

    is_bit_set!(is_up_to_date, IndexEntryExtendedFlag::UPTODATE);
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Flags for APIs that add files matching pathspec
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct IndexAddOption: u32 {
        /// Adds files that are not ignored to the index
        const DEFAULT = 0;
        /// Allows adding otherwise ignored files to the index
        const FORCE = 1;
        const DISABLE_PATHSPEC_MATCH =
                2;
        const CHECK_PATHSPEC = 1 << 2;
    }
}

#[cfg(feature = "unstable-todo")]
impl IndexAddOption {
    is_bit_set!(is_default, IndexAddOption::DEFAULT);

    is_bit_set!(is_force, IndexAddOption::FORCE);

    is_bit_set!(
        is_disable_pathspec_match,
        IndexAddOption::DISABLE_PATHSPEC_MATCH
    );

    is_bit_set!(is_check_pathspec, IndexAddOption::CHECK_PATHSPEC);
}

#[cfg(feature = "unstable-todo")]
impl Default for IndexAddOption {
    fn default() -> Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Flags for `Repository::open`
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct RepositoryOpenFlags: u32 {
        /// Only open the specified path; don't walk upward searching.
        const NO_SEARCH = 1;
        /// Search across filesystem boundaries.
        const CROSS_FS = 1 << 1;
        /// Force opening as bare repository, and defer loading its config.
        const BARE = 1 << 2;
        /// Don't try appending `/.git` to the specified repository path.
        const NO_DOTGIT = 1 << 3;
        /// Respect environment variables like `$GIT_DIR`.
        const FROM_ENV = 1 << 4;
    }
}

#[cfg(feature = "unstable-todo")]
impl RepositoryOpenFlags {
    is_bit_set!(is_no_search, RepositoryOpenFlags::NO_SEARCH);

    is_bit_set!(is_cross_fs, RepositoryOpenFlags::CROSS_FS);

    is_bit_set!(is_bare, RepositoryOpenFlags::BARE);

    is_bit_set!(is_no_dotgit, RepositoryOpenFlags::NO_DOTGIT);

    is_bit_set!(is_from_env, RepositoryOpenFlags::FROM_ENV);
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Flags for the return value of `Repository::revparse`
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct RevparseMode: u32 {
        /// The spec targeted a single object
        const SINGLE = 1;
        /// The spec targeted a range of commits
        const RANGE = 1 << 1;
        /// The spec used the `...` operator, which invokes special semantics.
        const MERGE_BASE = 1 << 2;
    }
}

#[cfg(feature = "unstable-todo")]
impl RevparseMode {
    is_bit_set!(is_no_single, RevparseMode::SINGLE);

    is_bit_set!(is_range, RevparseMode::RANGE);

    is_bit_set!(is_merge_base, RevparseMode::MERGE_BASE);
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// The results of `merge_analysis` indicating the merge opportunities.
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct MergeAnalysis: u32 {
        /// No merge is possible.
        const ANALYSIS_NONE = 0;
        /// A "normal" merge; both HEAD and the given merge input have diverged
        /// from their common ancestor. The divergent commits must be merged.
        const ANALYSIS_NORMAL = 1;
        /// All given merge inputs are reachable from HEAD, meaning the
        /// repository is up-to-date and no merge needs to be performed.
        const ANALYSIS_UP_TO_DATE = 1 << 1;
        /// The given merge input is a fast-forward from HEAD and no merge
        /// needs to be performed.  Instead, the client can check out the
        /// given merge input.
        const ANALYSIS_FASTFORWARD = 1 << 2;
        /// The HEAD of the current repository is "unborn" and does not point to
        /// a valid commit.  No merge can be performed, but the caller may wish
        /// to simply set HEAD to the target commit(s).
        const ANALYSIS_UNBORN = 1 << 3;
    }
}

#[cfg(feature = "unstable-todo")]
impl MergeAnalysis {
    is_bit_set!(is_none, MergeAnalysis::ANALYSIS_NONE);

    is_bit_set!(is_normal, MergeAnalysis::ANALYSIS_NORMAL);

    is_bit_set!(is_up_to_date, MergeAnalysis::ANALYSIS_UP_TO_DATE);

    is_bit_set!(is_fast_forward, MergeAnalysis::ANALYSIS_FASTFORWARD);

    is_bit_set!(is_unborn, MergeAnalysis::ANALYSIS_UNBORN);
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// The user's stated preference for merges.
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct MergePreference: u32 {
        /// No configuration was found that suggests a preferred behavior for
        /// merge.
        const NONE = 0;
        /// There is a `merge.ff=false` configuration setting, suggesting that
        /// the user does not want to allow a fast-forward merge.
        const NO_FAST_FORWARD = 1;
        /// There is a `merge.ff=only` configuration setting, suggesting that
        /// the user only wants fast-forward merges.
        const FASTFORWARD_ONLY = 1 << 1;
    }
}

#[cfg(feature = "unstable-todo")]
impl MergePreference {
    is_bit_set!(is_none, MergePreference::NONE);

    is_bit_set!(is_no_fast_forward, MergePreference::NO_FAST_FORWARD);

    is_bit_set!(is_fastforward_only, MergePreference::FASTFORWARD_ONLY);
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Flags controlling the behavior of ODB lookup operations
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct OdbLookupFlags: u32 {
        /// Don't call `Odb::refresh` if the lookup fails. Useful when doing
        /// a batch of lookup operations for objects that may legitimately not
        /// exist. When using this flag, you may wish to manually call
        /// `Odb::refresh` before processing a batch of objects.
        const NO_REFRESH = 1;
    }
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// How to handle reference updates.
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct RemoteUpdateFlags: u32 {
       /// Write the fetch results to FETCH_HEAD.
       const UPDATE_FETCHHEAD = 1;
       /// Report unchanged tips in the update_tips callback.
       const REPORT_UNCHANGED = 1 << 1;
    }
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Status flags for a single file
    ///
    /// A combination of these values will be returned to indicate the status of
    /// a file.  Status compares the working directory, the index, and the
    /// current HEAD of the repository.  The `STATUS_INDEX_*` set of flags
    /// represents the status of file in the index relative to the HEAD, and the
    /// `STATUS_WT_*` set of flags represent the status of the file in the
    /// working directory relative to the index.
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct Status: u32 {
        const CURRENT = 0;

        const INDEX_NEW = 1;
        const INDEX_MODIFIED = 1 << 1;
        const INDEX_DELETED = 1 << 2;
        const INDEX_RENAMED = 1 << 3;
        const INDEX_TYPECHANGE = 1 << 4;

        const WT_NEW = 1 << 7;
        const WT_MODIFIED = 1 << 8;
        const WT_DELETED = 1 << 9;
        const WT_TYPECHANGE = 1 << 10;
        const WT_RENAMED = 1 << 11;
        const WT_UNREADABLE = 1 << 12;

        const IGNORED = 1 << 14;
        const CONFLICTED = 1 << 15;
    }
}

#[cfg(feature = "unstable-todo")]
impl Status {
    is_bit_set!(is_index_new, Status::INDEX_NEW);

    is_bit_set!(is_index_modified, Status::INDEX_MODIFIED);

    is_bit_set!(is_index_deleted, Status::INDEX_DELETED);

    is_bit_set!(is_index_renamed, Status::INDEX_RENAMED);

    is_bit_set!(is_index_typechange, Status::INDEX_TYPECHANGE);

    is_bit_set!(is_wt_new, Status::WT_NEW);

    is_bit_set!(is_wt_modified, Status::WT_MODIFIED);

    is_bit_set!(is_wt_deleted, Status::WT_DELETED);

    is_bit_set!(is_wt_typechange, Status::WT_TYPECHANGE);

    is_bit_set!(is_wt_renamed, Status::WT_RENAMED);

    is_bit_set!(is_ignored, Status::IGNORED);

    is_bit_set!(is_conflicted, Status::CONFLICTED);
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Mode options for RepositoryInitOptions
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct RepositoryInitMode: u32 {
        /// Use permissions configured by umask - the default
        const SHARED_UMASK = 0;
        /// Use `--shared=group` behavior, chmod'ing the new repo to be
        /// group writable and \"g+sx\" for sticky group assignment
        const SHARED_GROUP = 1533;
        /// Use `--shared=all` behavior, adding world readability.
        const SHARED_ALL = 1535;
    }
}

#[cfg(feature = "unstable-todo")]
impl RepositoryInitMode {
    is_bit_set!(is_shared_umask, RepositoryInitMode::SHARED_UMASK);

    is_bit_set!(is_shared_group, RepositoryInitMode::SHARED_GROUP);

    is_bit_set!(is_shared_all, RepositoryInitMode::SHARED_ALL);
}

#[cfg(feature = "unstable-todo")]
/// What type of change is described by a `DiffDelta`?
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Delta {
    /// No changes
    Unmodified,
    /// Entry does not exist in old version
    Added,
    /// Entry does not exist in new version
    Deleted,
    /// Entry content changed between old and new
    Modified,
    /// Entry was renamed between old and new
    Renamed,
    /// Entry was copied from another old entry
    Copied,
    /// Entry is ignored item in workdir
    Ignored,
    /// Entry is untracked item in workdir
    Untracked,
    /// Type of entry changed between old and new
    Typechange,
    /// Entry is unreadable
    Unreadable,
    /// Entry in the index is conflicted
    Conflicted,
}

#[cfg(feature = "unstable-todo")]
/// Valid modes for index and tree entries.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FileMode {
    /// Unreadable
    Unreadable,
    /// Tree
    Tree,
    /// Blob
    Blob,
    /// Group writable blob. Obsolete mode kept for compatibility reasons
    BlobGroupWritable,
    /// Blob executable
    BlobExecutable,
    /// Link
    Link,
    /// Commit
    Commit,
}

#[cfg(feature = "unstable-todo")]
impl From<FileMode> for i32 {
    fn from(mode: FileMode) -> Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl From<FileMode> for u32 {
    fn from(mode: FileMode) -> Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Return codes for submodule status.
    ///
    /// A combination of these flags will be returned to describe the status of a
    /// submodule.  Depending on the "ignore" property of the submodule, some of
    /// the flags may never be returned because they indicate changes that are
    /// supposed to be ignored.
    ///
    /// Submodule info is contained in 4 places: the HEAD tree, the index, config
    /// files (both .git/config and .gitmodules), and the working directory.  Any
    /// or all of those places might be missing information about the submodule
    /// depending on what state the repo is in.  We consider all four places to
    /// build the combination of status flags.
    ///
    /// There are four values that are not really status, but give basic info
    /// about what sources of submodule data are available.  These will be
    /// returned even if ignore is set to "ALL".
    ///
    /// * IN_HEAD   - superproject head contains submodule
    /// * IN_INDEX  - superproject index contains submodule
    /// * IN_CONFIG - superproject gitmodules has submodule
    /// * IN_WD     - superproject workdir has submodule
    ///
    /// The following values will be returned so long as ignore is not "ALL".
    ///
    /// * INDEX_ADDED       - in index, not in head
    /// * INDEX_DELETED     - in head, not in index
    /// * INDEX_MODIFIED    - index and head don't match
    /// * WD_UNINITIALIZED  - workdir contains empty directory
    /// * WD_ADDED          - in workdir, not index
    /// * WD_DELETED        - in index, not workdir
    /// * WD_MODIFIED       - index and workdir head don't match
    ///
    /// The following can only be returned if ignore is "NONE" or "UNTRACKED".
    ///
    /// * WD_INDEX_MODIFIED - submodule workdir index is dirty
    /// * WD_WD_MODIFIED    - submodule workdir has modified files
    ///
    /// Lastly, the following will only be returned for ignore "NONE".
    ///
    /// * WD_UNTRACKED      - workdir contains untracked files
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct SubmoduleStatus: u32 {
        const IN_HEAD = 1;
        const IN_INDEX = 1 << 1;
        const IN_CONFIG = 1 << 2;
        const IN_WD = 1 << 3;
        const INDEX_ADDED = 1 << 4;
        const INDEX_DELETED = 1 << 5;
        const INDEX_MODIFIED = 1 << 6;
        const WD_UNINITIALIZED =
                128;
        const WD_ADDED = 1 << 8;
        const WD_DELETED = 1 << 9;
        const WD_MODIFIED = 1 << 10;
        const WD_INDEX_MODIFIED =
                2048;
        const WD_WD_MODIFIED = 1 << 12;
        const WD_UNTRACKED = 1 << 13;
    }
}

#[cfg(feature = "unstable-todo")]
impl SubmoduleStatus {
    is_bit_set!(is_in_head, SubmoduleStatus::IN_HEAD);

    is_bit_set!(is_in_index, SubmoduleStatus::IN_INDEX);

    is_bit_set!(is_in_config, SubmoduleStatus::IN_CONFIG);

    is_bit_set!(is_in_wd, SubmoduleStatus::IN_WD);

    is_bit_set!(is_index_added, SubmoduleStatus::INDEX_ADDED);

    is_bit_set!(is_index_deleted, SubmoduleStatus::INDEX_DELETED);

    is_bit_set!(is_index_modified, SubmoduleStatus::INDEX_MODIFIED);

    is_bit_set!(is_wd_uninitialized, SubmoduleStatus::WD_UNINITIALIZED);

    is_bit_set!(is_wd_added, SubmoduleStatus::WD_ADDED);

    is_bit_set!(is_wd_deleted, SubmoduleStatus::WD_DELETED);

    is_bit_set!(is_wd_modified, SubmoduleStatus::WD_MODIFIED);

    is_bit_set!(is_wd_wd_modified, SubmoduleStatus::WD_WD_MODIFIED);

    is_bit_set!(is_wd_untracked, SubmoduleStatus::WD_UNTRACKED);
}

#[cfg(feature = "unstable-todo")]
/// Submodule ignore values
///
/// These values represent settings for the `submodule.$name.ignore`
/// configuration value which says how deeply to look at the working
/// directory when getting the submodule status.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SubmoduleIgnore {
    /// Use the submodule's configuration
    Unspecified,
    /// Any change or untracked file is considered dirty
    None,
    /// Only dirty if tracked files have changed
    Untracked,
    /// Only dirty if HEAD has moved
    Dirty,
    /// Never dirty
    All,
}

#[cfg(feature = "unstable-todo")]
/// Submodule update values
///
/// These values represent settings for the `submodule.$name.update`
/// configuration value which says how to handle `git submodule update`
/// for this submodule. The value is usually set in the ".gitmodules"
/// file and copied to ".git/config" when the submodule is initialized.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SubmoduleUpdate {
    /// The default; when a submodule is updated, checkout the new detached
    /// HEAD to the submodule directory.
    Checkout,
    /// Update by rebasing the current checked out branch onto the commit from
    /// the superproject.
    Rebase,
    /// Update by merging the commit in the superproject into the current
    /// checkout out branch of the submodule.
    Merge,
    /// Do not update this submodule even when the commit in the superproject
    /// is updated.
    None,
    /// Not used except as static initializer when we don't want any particular
    /// update rule to be specified.
    Default,
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// ...
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct PathspecFlags: u32 {
        /// Use the default pathspec matching configuration.
        const DEFAULT = 0;
        /// Force matching to ignore case, otherwise matching will use native
        /// case sensitivity of the platform filesystem.
        const IGNORE_CASE = 1;
        /// Force case sensitive matches, otherwise match will use the native
        /// case sensitivity of the platform filesystem.
        const USE_CASE = 1 << 1;
        /// Disable glob patterns and just use simple string comparison for
        /// matching.
        const NO_GLOB = 1 << 2;
        /// Means that match functions return the error code `NotFound` if no
        /// matches are found. By default no matches is a success.
        const NO_MATCH_ERROR = 1 << 3;
        /// Means that the list returned should track which patterns matched
        /// which files so that at the end of the match we can identify patterns
        /// that did not match any files.
        const FIND_FAILURES = 1 << 4;
        /// Means that the list returned does not need to keep the actual
        /// matching filenames. Use this to just test if there were any matches
        /// at all or in combination with `PATHSPEC_FAILURES` to validate a
        /// pathspec.
        const FAILURES_ONLY = 1 << 5;
    }
}

#[cfg(feature = "unstable-todo")]
impl PathspecFlags {
    is_bit_set!(is_default, PathspecFlags::DEFAULT);

    is_bit_set!(is_ignore_case, PathspecFlags::IGNORE_CASE);

    is_bit_set!(is_use_case, PathspecFlags::USE_CASE);

    is_bit_set!(is_no_glob, PathspecFlags::NO_GLOB);

    is_bit_set!(is_no_match_error, PathspecFlags::NO_MATCH_ERROR);

    is_bit_set!(is_find_failures, PathspecFlags::FIND_FAILURES);

    is_bit_set!(is_failures_only, PathspecFlags::FAILURES_ONLY);
}

#[cfg(feature = "unstable-todo")]
impl Default for PathspecFlags {
    fn default() -> Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Types of notifications emitted from checkouts.
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct CheckoutNotificationType: u32 {
        /// Notification about a conflict.
        const CONFLICT = 1;
        /// Notification about a dirty file.
        const DIRTY = 1 << 1;
        /// Notification about an updated file.
        const UPDATED = 1 << 2;
        /// Notification about an untracked file.
        const UNTRACKED = 1 << 3;
        /// Notification about an ignored file.
        const IGNORED = 1 << 4;
    }
}

#[cfg(feature = "unstable-todo")]
impl CheckoutNotificationType {
    is_bit_set!(is_conflict, CheckoutNotificationType::CONFLICT);

    is_bit_set!(is_dirty, CheckoutNotificationType::DIRTY);

    is_bit_set!(is_updated, CheckoutNotificationType::UPDATED);

    is_bit_set!(is_untracked, CheckoutNotificationType::UNTRACKED);

    is_bit_set!(is_ignored, CheckoutNotificationType::IGNORED);
}

#[cfg(feature = "unstable-todo")]
/// Possible output formats for diff data
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DiffFormat {
    /// full git diff
    Patch,
    /// just the headers of the patch
    PatchHeader,
    /// like git diff --raw
    Raw,
    /// like git diff --name-only
    NameOnly,
    /// like git diff --name-status
    NameStatus,
    /// git diff as used by git patch-id
    PatchId,
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Formatting options for diff stats
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct DiffStatsFormat: u32 {
        /// Don't generate any stats
        const NONE = 0;
        /// Equivalent of `--stat` in git
        const FULL = 1;
        /// Equivalent of `--shortstat` in git
        const SHORT = 1 << 1;
        /// Equivalent of `--numstat` in git
        const NUMBER = 1 << 2;
        /// Extended header information such as creations, renames and mode
        /// changes, equivalent of `--summary` in git
        const INCLUDE_SUMMARY = 1 << 3;
    }
}

#[cfg(feature = "unstable-todo")]
impl DiffStatsFormat {
    is_bit_set!(is_none, DiffStatsFormat::NONE);

    is_bit_set!(is_full, DiffStatsFormat::FULL);

    is_bit_set!(is_short, DiffStatsFormat::SHORT);

    is_bit_set!(is_number, DiffStatsFormat::NUMBER);

    is_bit_set!(is_include_summary, DiffStatsFormat::INCLUDE_SUMMARY);
}

#[cfg(feature = "unstable-todo")]
/// Automatic tag following options.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AutotagOption {
    /// Use the setting from the remote's configuration
    Unspecified,
    /// Ask the server for tags pointing to objects we're already downloading
    Auto,
    /// Don't ask for any tags beyond the refspecs
    None,
    /// Ask for all the tags
    All,
}

#[cfg(feature = "unstable-todo")]
/// Configuration for how pruning is done on a fetch
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FetchPrune {
    /// Use the setting from the configuration
    Unspecified,
    /// Force pruning on
    On,
    /// Force pruning off
    Off,
}

#[cfg(feature = "unstable-todo")]
/// Current progress of an operation to apply a stashed change
///
/// See [`StashApplyOptions::progress_cb()`] for further details.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum StashApplyProgress {
    /// None
    None,
    /// Loading the stashed data from the object database
    LoadingStash,
    /// The stored index is being analyzed
    AnalyzeIndex,
    /// The modified files are being analyzed
    AnalyzeModified,
    /// The untracked and ignored files are being analyzed
    AnalyzeUntracked,
    /// The untracked files are being written to disk
    CheckoutUntracked,
    /// The modified files are being written to disk
    CheckoutModified,
    /// The stash was applied successfully
    Done,
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Flags for applying stashed changes
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct StashApplyFlags: u32 {
        /// Default options if no additional customization is desired.
        const DEFAULT = 0;
        /// Try to reinstate not only the working tree's changes,
        /// but also the index's changes.
        const REINSTATE_INDEX = 1;
    }
}

#[cfg(feature = "unstable-todo")]
impl StashApplyFlags {
    is_bit_set!(is_default, StashApplyFlags::DEFAULT);

    is_bit_set!(is_reinstate_index, StashApplyFlags::REINSTATE_INDEX);
}

#[cfg(feature = "unstable-todo")]
impl Default for StashApplyFlags {
    fn default() -> Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Flags for use when stashing changes
    ///
    /// See [`StashSaveOptions::flags()`] and [`Repository::stash_save()`] for
    /// further details.
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct StashFlags: u32 {
        /// Default options if no additional customization is desired.
        const DEFAULT = 0;
        /// All changes already added to the index are left intact in
        /// the working directory
        const KEEP_INDEX = 1;
        /// All untracked files are also stashed and then cleaned up
        /// from the working directory
        const INCLUDE_UNTRACKED = 1 << 1;
        /// All ignored files are also stashed and then cleaned up from
        /// the working directory
        const INCLUDE_IGNORED = 1 << 2;
        /// All changes in the index and working directory are left intact
        const KEEP_ALL = 1 << 3;
    }
}

#[cfg(feature = "unstable-todo")]
impl StashFlags {
    is_bit_set!(is_default, StashFlags::DEFAULT);

    is_bit_set!(is_keep_index, StashFlags::KEEP_INDEX);

    is_bit_set!(is_include_untracked, StashFlags::INCLUDE_UNTRACKED);

    is_bit_set!(is_include_ignored, StashFlags::INCLUDE_IGNORED);
}

#[cfg(feature = "unstable-todo")]
impl Default for StashFlags {
    fn default() -> Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct AttrCheckFlags: u32 {
        /// Check the working directory, then the index.
        const FILE_THEN_INDEX = 0;
        /// Check the index, then the working directory.
        const INDEX_THEN_FILE = 1;
        /// Check the index only.
        const INDEX_ONLY = 1 << 1;
        /// Do not use the system gitattributes file.
        const NO_SYSTEM = 1 << 2;
    }
}

#[cfg(feature = "unstable-todo")]
impl Default for AttrCheckFlags {
    fn default() -> Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Flags for a [`DiffDelta`]
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct DiffFlags: u32 {
        /// File(s) treated as binary data.
        const BINARY = 1;
        /// File(s) treated as text data.
        const NOT_BINARY = 1 << 1;
        /// `id` value is known correct.
        const VALID_ID = 1 << 2;
        /// File exists at this side of the delta.
        const EXISTS = 1 << 3;
    }
}

#[cfg(feature = "unstable-todo")]
impl DiffFlags {
    is_bit_set!(is_binary, DiffFlags::BINARY);

    is_bit_set!(is_not_binary, DiffFlags::NOT_BINARY);

    is_bit_set!(has_valid_id, DiffFlags::VALID_ID);

    is_bit_set!(exists, DiffFlags::EXISTS);
}

#[cfg(feature = "unstable-todo")]
bitflags! {
    /// Options for [`Reference::normalize_name`].
    #[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
    pub struct ReferenceFormat: u32 {
        /// No particular normalization.
        const NORMAL = 0;
        /// Control whether one-level refname are accepted (i.e., refnames that
        /// do not contain multiple `/`-separated components). Those are
        /// expected to be written only using uppercase letters and underscore
        /// (e.g. `HEAD`, `FETCH_HEAD`).
        const ALLOW_ONELEVEL = 1;
        /// Interpret the provided name as a reference pattern for a refspec (as
        /// used with remote repositories). If this option is enabled, the name
        /// is allowed to contain a single `*` in place of a full pathname
        /// components (e.g., `foo/*/bar` but not `foo/bar*`).
        const REFSPEC_PATTERN = 1 << 1;
        /// Interpret the name as part of a refspec in shorthand form so the
        /// `ALLOW_ONELEVEL` naming rules aren't enforced and `main` becomes a
        /// valid name.
        const REFSPEC_SHORTHAND = 1 << 2;
    }
}

#[cfg(feature = "unstable-todo")]
impl ReferenceFormat {
    is_bit_set!(is_allow_onelevel, ReferenceFormat::ALLOW_ONELEVEL);

    is_bit_set!(is_refspec_pattern, ReferenceFormat::REFSPEC_PATTERN);

    is_bit_set!(is_refspec_shorthand, ReferenceFormat::REFSPEC_SHORTHAND);
}

#[cfg(feature = "unstable-todo")]
impl Default for ReferenceFormat {
    fn default() -> Self {
        todo!()
    }
}

#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;
