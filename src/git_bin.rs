#[derive(Clone, Debug, Default)]
pub struct GitBin {
    isolated_env: bool,
    isolated_user: bool,
    defaults: Option<Defaults>,
    test_author_committer: bool,
}

impl GitBin {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn as_path(&self) -> &std::path::Path {
        std::path::Path::new("git")
    }

    pub fn to_command(&self) -> std::process::Command {
        let mut cmd = std::process::Command::new(self.as_path());

        if self.isolated_env {
            for key in std::env::vars_os().filter_map(|(key, _)| key.into_string().ok()) {
                // `GIT_EXEC_PATH` may be needed to locate `git` subcommands.
                if key.eq_ignore_ascii_case("GIT_EXEC_PATH") {
                    continue;
                }

                // Ignore case for Windows.
                let git_prefix = "GIT_";
                if key
                    .get(..git_prefix.len())
                    .is_some_and(|p| p.eq_ignore_ascii_case(git_prefix))
                {
                    cmd.env_remove(key);
                }
            }
        }

        if self.isolated_user {
            // Git for Windows translates `/dev/null` to `NUL`.
            // Some versions reject `NUL` when passed directly.
            const NULL_DEVICE: &str = "/dev/null";
            cmd.arg("-c")
                .arg(format!("core.attributesFile={NULL_DEVICE}"));
            cmd.env("HOME", NULL_DEVICE)
                .env("XDG_CONFIG_HOME", NULL_DEVICE)
                .env("GIT_CONFIG_GLOBAL", NULL_DEVICE)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_ATTR_NOSYSTEM", "1");
        }

        if let Some(defaults) = self.defaults {
            match defaults {
                Defaults::V2 => {
                    cmd.env("GIT_DEFAULT_HASH", "sha1")
                        .env("GIT_DEFAULT_REF_FORMAT", "files")
                        .args(["-c", "init.defaultBranch=master"]);
                }
                Defaults::V3 => {
                    cmd.env("GIT_DEFAULT_HASH", "sha256")
                        .env("GIT_DEFAULT_REF_FORMAT", "reftable")
                        .args(["-c", "init.defaultBranch=main"]);
                }
            }
        }

        if self.test_author_committer {
            cmd.env("GIT_AUTHOR_NAME", "Test Author")
                .env("GIT_AUTHOR_EMAIL", "author@example.org")
                .env("GIT_COMMITTER_NAME", "Test Committer")
                .env("GIT_COMMITTER_EMAIL", "committer@example.org");
        }

        cmd
    }

    /// Isolate the `git` process from env-based configuration.
    ///
    /// Preserves `GIT_EXEC_PATH` so Git can find its subcommands.
    pub fn isolated_env(&mut self) -> &mut Self {
        self.isolated_env = true;
        self
    }

    /// Isolate the `git` process from user and system configuration and attributes.
    pub fn isolated_user(&mut self) -> &mut Self {
        self.isolated_user = true;
        self
    }

    /// Override user-configured defaults for new repositories with Git 2.x defaults.
    ///
    /// Replaces any previous selection of [`Self::force_defaults_v3`].
    pub fn force_defaults_v2(&mut self) -> &mut Self {
        self.defaults = Some(Defaults::V2);
        self
    }

    /// Override user-configured defaults for new repositories with the planned Git 3.0 defaults.
    ///
    /// Replaces any previous selection of [`Self::force_defaults_v2`].
    ///
    /// **Required minimum Git version:** 2.45
    pub fn force_defaults_v3(&mut self) -> &mut Self {
        self.defaults = Some(Defaults::V3);
        self
    }

    /// *For tests:* set fixed author and committer identities to be independent of the user's Git
    /// configuration.
    ///
    /// This is particularly helpful for CI environments where they may not be set at all,
    /// causing tests to pass locally but fail in CI.
    pub fn test_author_committer(&mut self) -> &mut Self {
        self.test_author_committer = true;
        self
    }
}

#[derive(Clone, Copy, Debug)]
enum Defaults {
    V2,
    V3,
}
