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
        .map(|repo| (relative(repo.path()), repo.workdir().map(relative)))
        .map_err(|err| err.code());

    let reference = git2::Repository::open(open_path)
        .map(|repo| (relative(repo.path()), repo.workdir().map(relative)))
        .map_err(|err| err.code());

    assert_eq!(actual.to_debug(), reference.to_debug());
    assert(fixture).eq(actual.to_debug(), expected);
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
    let mut cmd = std::process::Command::new("git");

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

    assert.redact_with(redactions)
}
