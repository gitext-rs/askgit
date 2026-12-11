use std::path::Path;

use snapbox::dir::DirRoot;
use snapbox::prelude::*;
use snapbox::str;

#[test]
fn open_worktree() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &[]);
    let open_path = fixture.path().unwrap().join("repo");

    assert_open(
        &fixture,
        &open_path,
        str![[r#"
Ok(
    (
        "repo/.git",
        Some(
            "repo",
        ),
    ),
)

"#]],
    );
}

#[test]
fn open_git_directory() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &[]);
    let open_path = fixture.path().unwrap().join("repo/.git");

    assert_open(
        &fixture,
        &open_path,
        str![[r#"
Ok(
    (
        "repo/.git",
        Some(
            "repo",
        ),
    ),
)

"#]],
    );
}

#[test]
fn open_bare_directory() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &["--bare"]);
    let open_path = fixture.path().unwrap().join("repo");

    assert_open(
        &fixture,
        &open_path,
        str![[r#"
Ok(
    (
        "repo",
        None,
    ),
)

"#]],
    );
}

#[test]
fn open_gitfile() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &["--separate-git-dir=meta"]);
    let open_path = fixture.path().unwrap().join("repo");

    assert_open(
        &fixture,
        &open_path,
        str![[r#"
Ok(
    (
        "meta",
        Some(
            "repo",
        ),
    ),
)

"#]],
    );

    std::fs::write(open_path.join(".git"), "gitdir: ../meta\r\n").unwrap();
    assert_open(
        &fixture,
        &open_path,
        str![[r#"
Ok(
    (
        "meta",
        Some(
            "repo",
        ),
    ),
)

"#]],
    );
}

#[test]
fn open_missing_path() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &[]);
    let open_path = fixture.path().unwrap().join("repo/missing");

    assert_open(
        &fixture,
        &open_path,
        str![[r#"
Err(
    NotFound,
)

"#]],
    );
}

#[test]
fn open_malformed_gitfile() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &["--separate-git-dir=meta"]);
    let open_path = fixture.path().unwrap().join("repo");
    std::fs::write(open_path.join(".git"), "invalid").unwrap();

    let err = askgit::Repository::open(&open_path).unwrap_err();

    assert!(git2::Repository::open(&open_path).is_err());
    assert(&fixture).eq(
        err.to_debug(),
        str![[r#"
Error {
    code: Invalid,
    class: Repository,
    message: "cannot open repository at [TEMP][..]/repo: invalid repository metadata at [TEMP][..]/repo[..]/.git",
}

"#]],
    );
    assert(&fixture).eq(
        err.to_string(),
        str![
            "cannot open repository at [TEMP]/repo: invalid repository metadata at [TEMP]/repo/.git"
        ],
    );
}

#[test]
fn open_defers_directory_validation() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &[]);
    let open_path = fixture.path().unwrap().join("repo/nested");
    std::fs::create_dir_all(&open_path).unwrap();

    let repo = askgit::Repository::open(&open_path).unwrap();

    let err = git2::Repository::open(&open_path).err().unwrap();
    assert_eq!(err.code(), git2::ErrorCode::NotFound);
    assert_eq!(repo.path(), open_path);
    assert_eq!(repo.workdir(), None);
}

#[test]
fn open_linked_worktree() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &[]);
    let root = fixture.path().unwrap().join("repo");
    let open_path = fixture.path().unwrap().join("linked");
    let output = git_cmd()
        .current_dir(&root)
        .args(["commit", "--allow-empty", "-m", "initial"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let output = git_cmd()
        .current_dir(&root)
        .args(["worktree", "add", "--detach"])
        .arg(&open_path)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");

    let repo = askgit::Repository::open(&open_path).unwrap();
    let reference = git2::Repository::open(&open_path).unwrap();
    let output = git_cmd()
        .current_dir(&open_path)
        .args(["rev-parse", "--git-common-dir"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let git_common = std::str::from_utf8(&output.stdout)
        .unwrap()
        .trim_end_matches(['\r', '\n']);

    assert_ne!(repo.path(), repo.commondir());
    assert_eq!(
        repo.commondir(),
        reference.commondir().canonicalize().unwrap()
    );
    assert_eq!(
        repo.commondir(),
        open_path.join(git_common).canonicalize().unwrap()
    );
    let base = fixture.path().unwrap().canonicalize().unwrap();
    let relative = repo.commondir().strip_prefix(&base).unwrap();
    assert(&fixture).eq(relative.to_str().unwrap(), str!["repo/.git"]);
}

fn assert_open(fixture: &DirRoot, open_path: &Path, expected: snapbox::data::Inline) {
    // Compare locations across different spellings of gitfile targets.
    // Keep snapshots independent of the temporary directory and platform.
    let base = fixture.path().unwrap().canonicalize().unwrap();
    let relative = |path: &Path| {
        assert!(path.is_absolute());
        path.canonicalize()
            .unwrap()
            .strip_prefix(&base)
            .unwrap()
            .to_str()
            .unwrap()
            .replace(std::path::MAIN_SEPARATOR, "/")
    };

    let actual = askgit::Repository::open(open_path)
        .map(|repo| {
            assert_eq!(relative(repo.commondir()), relative(repo.path()));
            (relative(repo.path()), repo.workdir().map(relative))
        })
        .map_err(|err| err.code());

    let reference = git2::Repository::open(open_path)
        .map(|repo| {
            assert_eq!(relative(repo.commondir()), relative(repo.path()));
            (relative(repo.path()), repo.workdir().map(relative))
        })
        .map_err(|err| err.code());

    assert_eq!(actual.to_debug(), reference.to_debug());
    assert(fixture).eq(actual.to_debug(), expected);
}

#[test]
fn open_bare_repository() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &["--bare"]);
    let open_path = fixture.path().unwrap().join("repo");

    assert_open_bare(&fixture, &open_path, str![r#"("repo", None)"#]);
}

#[test]
fn open_bare_git_directory() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &[]);
    let open_path = fixture.path().unwrap().join("repo/.git");

    assert_open_bare(&fixture, &open_path, str![r#"("repo/.git", None)"#]);
}

#[test]
fn open_bare_missing_path() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &["--bare"]);
    let open_path = fixture.path().unwrap().join("repo/missing");

    let err = askgit::Repository::open_bare(&open_path).unwrap_err();

    let reference = git2::Repository::open_bare(&open_path).err().unwrap();
    assert_eq!(err.code().to_debug(), reference.code().to_debug());
    assert(&fixture).eq(
        err.to_debug(),
        str![[r#"
Error {
    code: NotFound,
    class: Repository,
    message: "cannot open repository at [TEMP][..]/repo[..]/missing: [NOT_FOUND]",
}

"#]],
    );
    assert(&fixture).eq(
        err.to_string(),
        str!["cannot open repository at [TEMP]/repo/missing: [NOT_FOUND]"],
    );
}

#[test]
fn open_bare_rejects_gitfile() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &["--separate-git-dir=meta"]);
    let open_path = fixture.path().unwrap().join("repo/.git");

    let err = askgit::Repository::open_bare(&open_path).unwrap_err();

    let reference = git2::Repository::open_bare(&open_path).err().unwrap();
    assert_eq!(reference.code(), git2::ErrorCode::NotFound);
    assert(&fixture).eq(
        err.to_debug(),
        str![[r#"
Error {
    code: Invalid,
    class: Repository,
    message: "cannot open repository at [TEMP][..]/repo[..]/.git: invalid repository metadata at [TEMP][..]/.git",
}

"#]]
    );
    assert(&fixture).eq(
        err.to_string(),
        str![
            "cannot open repository at [TEMP]/repo/.git: invalid repository metadata at [TEMP][..]/.git"
        ]
    );
}

#[test]
fn open_bare_defers_directory_validation() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &[]);
    let open_path = fixture.path().unwrap().join("repo");

    let repo = askgit::Repository::open_bare(&open_path).unwrap();
    let err = git2::Repository::open_bare(&open_path).err().unwrap();

    assert_eq!(err.code(), git2::ErrorCode::NotFound);
    assert_eq!(repo.path(), open_path);
    assert_eq!(repo.workdir(), None);
}

fn assert_open_bare(fixture: &DirRoot, open_path: &Path, expected: snapbox::data::Inline) {
    let repo = askgit::Repository::open_bare(open_path).unwrap();
    let reference = git2::Repository::open_bare(open_path).unwrap();

    assert_eq!(repo.path(), open_path);
    assert_eq!(
        repo.path().canonicalize().unwrap(),
        reference.path().canonicalize().unwrap()
    );
    assert_eq!(
        repo.commondir().canonicalize().unwrap(),
        reference.commondir().canonicalize().unwrap()
    );
    assert_eq!(repo.workdir(), reference.workdir());

    let relative = repo.path().strip_prefix(fixture.path().unwrap()).unwrap();
    let relative = relative
        .to_str()
        .unwrap()
        .replace(std::path::MAIN_SEPARATOR, "/");
    assert(fixture).eq(format!("{:?}", (relative, repo.workdir())), expected);
}

#[test]
fn discover_worktree() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &[]);
    let open_path = fixture.path().unwrap().join("repo/src/nested");
    std::fs::create_dir_all(&open_path).unwrap();

    assert_discover(&fixture, &open_path, str![r#"("repo/.git", Some("repo"))"#]);
}

#[test]
fn discover_nearest_worktree_from_file() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &[]);
    let root = fixture.path().unwrap().join("repo");
    let output = git_cmd()
        .current_dir(&root)
        .args(["init", "--template=", "inner"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let open_path = root.join("inner/file");
    std::fs::write(&open_path, "").unwrap();

    assert_discover(
        &fixture,
        &open_path,
        str![r#"("repo/inner/.git", Some("repo/inner"))"#],
    );
}

#[test]
fn discover_bare_repository() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &["--bare"]);
    let open_path = fixture.path().unwrap().join("repo/objects");

    assert_discover(&fixture, &open_path, str![r#"("repo", None)"#]);
}

#[test]
fn discover_gitfile() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &["--separate-git-dir=meta"]);
    let open_path = fixture.path().unwrap().join("repo/nested");
    std::fs::create_dir_all(&open_path).unwrap();

    let repo = askgit::Repository::discover(&open_path).unwrap();
    let reference = git2::Repository::discover(&open_path).unwrap();

    let base = fixture.path().unwrap().canonicalize().unwrap();
    assert_eq!(
        repo.path().canonicalize().unwrap(),
        reference.path().canonicalize().unwrap()
    );
    assert_eq!(repo.path().canonicalize().unwrap(), base.join("meta"));

    let output = git_cmd()
        .current_dir(&open_path)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let git_root = std::str::from_utf8(&output.stdout).unwrap();
    let git_root = Path::new(git_root.trim_end_matches(['\r', '\n']));

    // We follow `git` in using the directory containing the gitfile as the worktree.
    // `git2` reopens the separate Git directory and infers the worktree from its parent.
    assert_eq!(repo.workdir().unwrap(), git_root.canonicalize().unwrap());
    assert_eq!(reference.workdir().unwrap().canonicalize().unwrap(), base);
    let workdir = repo.workdir().unwrap().strip_prefix(&base).unwrap();
    assert(&fixture).eq(workdir.to_str().unwrap(), str!["repo"]);
}

#[test]
fn discover_no_repository() {
    let fixture = DirRoot::mutable_temp().unwrap();
    let open_path = fixture.path().unwrap();

    let err = askgit::Repository::discover(open_path).unwrap_err();
    let reference = git2::Repository::discover(open_path).err().unwrap();

    assert_eq!(reference.code(), git2::ErrorCode::NotFound);
    assert_eq!(err.code(), askgit::ErrorCode::NotFound);
    assert_eq!(err.class(), askgit::ErrorClass::Repository);
    assert(&fixture).eq(
        err.message(),
        str!["no repository found at or above [TEMP]"],
    );
}

fn assert_discover(fixture: &DirRoot, open_path: &Path, expected: snapbox::data::Inline) {
    let repo = askgit::Repository::discover(open_path).unwrap();
    let reference = git2::Repository::discover(open_path).unwrap();

    // Compare physical locations and keep temporary paths out of the snapshot.
    let base = fixture.path().unwrap().canonicalize().unwrap();
    let relative = |path: &Path| {
        assert!(path.is_absolute());
        path.canonicalize()
            .unwrap()
            .strip_prefix(&base)
            .unwrap()
            .to_str()
            .unwrap()
            .replace(std::path::MAIN_SEPARATOR, "/")
    };
    let actual = (relative(repo.path()), repo.workdir().map(relative));
    let reference = (
        relative(reference.path()),
        reference.workdir().map(relative),
    );

    assert_eq!(actual, reference);
    assert(fixture).eq(format!("{actual:?}"), expected);
}

#[test]
fn is_shallow_clone() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &[]);
    let base = fixture.path().unwrap();
    let source = base.join("repo");
    for message in ["first", "second"] {
        let output = git_cmd()
            .current_dir(&source)
            .args(["commit", "--allow-empty", "-m", message])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
    assert_shallow(&fixture, &source, str!["false"], false);

    // Local clones ignore `--depth` unless the local optimization is disabled.
    let output = git_cmd()
        .current_dir(base)
        .args(["clone", "--no-local", "--depth=1", "repo", "clone"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let open_path = base.join("clone");
    assert_shallow(&fixture, &open_path, str!["true"], true);

    let linked = base.join("linked");
    let output = git_cmd()
        .current_dir(&open_path)
        .args(["worktree", "add", "--detach"])
        .arg(&linked)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");

    // `git2` checks the private Git directory and misses the shared `shallow` file.
    assert_shallow(&fixture, &linked, str!["true"], false);
}

#[test]
fn is_shallow_empty_file() {
    let fixture = DirRoot::mutable_temp().unwrap();
    init(&fixture, &["--bare"]);
    let open_path = fixture.path().unwrap().join("repo");
    std::fs::write(open_path.join("shallow"), "").unwrap();

    // `git2` requires the file to be nonempty.
    assert_shallow(&fixture, &open_path, str!["true"], false);
}

fn assert_shallow(
    fixture: &DirRoot,
    open_path: &Path,
    expected: snapbox::data::Inline,
    expected_git2: bool,
) {
    let actual = askgit::Repository::open(open_path).unwrap().is_shallow();
    let reference = git2::Repository::open(open_path).unwrap().is_shallow();

    let output = git_cmd()
        .current_dir(open_path)
        .args(["rev-parse", "--is-shallow-repository"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let git = std::str::from_utf8(&output.stdout)
        .unwrap()
        .trim()
        .parse::<bool>()
        .unwrap();

    assert_eq!(actual, git);
    assert_eq!(reference, expected_git2);
    assert(fixture).eq(actual.to_string(), expected);
}

fn init(fixture: &DirRoot, options: &[&str]) {
    let output = git_cmd()
        .current_dir(fixture.path().unwrap())
        .args(["init", "--template="])
        .args(options)
        .arg("repo")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git init failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn git_cmd() -> std::process::Command {
    let mut cmd = askgit::GitBin::new().to_command();

    for key in std::env::vars_os().filter_map(|(key, _)| key.into_string().ok()) {
        // `GIT_EXEC_PATH` may be needed to locate git subcommands
        if key.eq_ignore_ascii_case("GIT_EXEC_PATH") {
            continue;
        }

        // ignore case for Windows
        let git_prefix = "GIT_";
        if key
            .get(..git_prefix.len())
            .is_some_and(|p| p.eq_ignore_ascii_case(git_prefix))
        {
            cmd.env_remove(key);
        }
    }

    cmd.arg("-c").arg("core.fsmonitor=false");

    // Git for Windows internally translates `/dev/null` to `NUL`
    // (and funny that some versions reject plain `NUL`)
    const NULL_DEVICE: &str = "/dev/null";
    cmd.arg("-c")
        .arg(format!("core.attributesFile={NULL_DEVICE}"));

    cmd.env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_ATTR_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", NULL_DEVICE);

    cmd.env("GIT_AUTHOR_NAME", "Test Author")
        .env("GIT_AUTHOR_EMAIL", "author@example.org")
        .env("GIT_COMMITTER_NAME", "Test Committer")
        .env("GIT_COMMITTER_EMAIL", "committer@example.org");

    // Ensure consistency across versions
    cmd.env("GIT_DEFAULT_HASH", "sha1")
        .env("GIT_DEFAULT_REF_FORMAT", "files");

    cmd
}

fn assert(fixture: &DirRoot) -> snapbox::Assert {
    static MIN_LITERAL_REDACTIONS: &[(&str, &str)] = &[
        ("[BROKEN_PIPE]", "Broken pipe (os error 32)"),
        ("[BROKEN_PIPE]", "The pipe is being closed. (os error 232)"),
        // Unix message for an entity was not found
        ("[NOT_FOUND]", "No such file or directory (os error 2)"),
        // Windows message for an entity was not found
        (
            "[NOT_FOUND]",
            "The system cannot find the file specified. (os error 2)",
        ),
        (
            "[NOT_FOUND]",
            "The system cannot find the path specified. (os error 3)",
        ),
        ("[NOT_FOUND]", "Access is denied. (os error 5)"),
        ("[NOT_FOUND]", "program not found"),
        // Unix message for exit status
        ("[EXIT_STATUS]", "exit status"),
        // Windows message for exit status
        ("[EXIT_STATUS]", "exit code"),
    ];

    let assert = snapbox::Assert::new().action_env(snapbox::assert::DEFAULT_ACTION_ENV);

    let mut redactions = assert.redactions().clone();
    let root = fixture.path().unwrap();
    redactions.insert("[TEMP]", root.to_owned()).unwrap();

    // Inside a debug message the path is escaped without its own quotes.
    // A path redaction also matches the separators normalized by `snapbox`.
    let escaped = root.to_string_lossy().escape_debug().to_string();
    redactions
        .insert("[TEMP]", std::path::PathBuf::from(escaped))
        .unwrap();

    redactions
        .extend(MIN_LITERAL_REDACTIONS.iter().cloned())
        .unwrap();

    assert.redact_with(redactions)
}
