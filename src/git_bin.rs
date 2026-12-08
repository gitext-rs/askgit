#[derive(Clone, Debug, Default)]
pub struct GitBin {
    _private: (),
}

impl GitBin {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn as_path(&self) -> &std::path::Path {
        std::path::Path::new("git")
    }

    pub fn to_command(&self) -> std::process::Command {
        std::process::Command::new(self.as_path())
    }
}
