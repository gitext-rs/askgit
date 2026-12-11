#[derive(Clone, Debug, Default)]
pub struct GitBin {
    isolated_env: bool,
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

        cmd
    }

    /// Isolate the `git` process from env-based configuration.
    ///
    /// Preserves `GIT_EXEC_PATH` so Git can find its subcommands.
    pub fn isolated_env(&mut self) -> &mut Self {
        self.isolated_env = true;
        self
    }
}
