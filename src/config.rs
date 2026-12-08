#[cfg(feature = "unstable-todo")]
use std::path::PathBuf;

#[cfg(feature = "unstable-todo")]
use crate::ConfigLevel;
#[cfg(feature = "unstable-todo")]
use crate::Error;

#[cfg(feature = "unstable-todo")]
/// A structure representing a git configuration key/value store
pub struct Config {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Config {
    #[cfg(feature = "unstable-todo")]
    /// Allocate a new configuration object
    ///
    /// This object is empty, so you have to add a file to it before you can do
    /// anything with it.
    pub fn new() -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new config instance containing a single on-disk file
    pub fn open(path: &std::path::Path) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Open the global, XDG and system configuration files
    ///
    /// Utility wrapper that finds the global, XDG and system configuration
    /// files and opens them into a single prioritized config object that can
    /// be used when accessing default config data outside a repository.
    pub fn open_default() -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Locate the path to the global configuration file
    ///
    /// The user or global configuration file is usually located in
    /// `$HOME/.gitconfig`.
    ///
    /// This method will try to guess the full path to that file, if the file
    /// exists. The returned path may be used on any method call to load
    /// the global configuration file.
    ///
    /// This method will not guess the path to the XDG compatible config file
    /// (`.config/git/config`).
    pub fn find_global() -> Result<PathBuf, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Locate the path to the system configuration file
    ///
    /// If /etc/gitconfig doesn't exist, it will look for `%PROGRAMFILES%`
    pub fn find_system() -> Result<PathBuf, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Locate the path to the global XDG compatible configuration file
    ///
    /// The XDG compatible configuration file is usually located in
    /// `$HOME/.config/git/config`.
    pub fn find_xdg() -> Result<PathBuf, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Add an on-disk config file instance to an existing config
    ///
    /// The on-disk file pointed at by path will be opened and parsed; it's
    /// expected to be a native Git config file following the default Git config
    /// syntax (see man git-config).
    ///
    /// Further queries on this config object will access each of the config
    /// file instances in order (instances with a higher priority level will be
    /// accessed first).
    pub fn add_file(
        &mut self,
        path: &std::path::Path,
        level: ConfigLevel,
        force: bool,
    ) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Delete a config variable from the config file with the highest level
    /// (usually the local one).
    pub fn remove(&mut self, name: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Remove multivar config variables in the config file with the highest level (usually the
    /// local one).
    ///
    /// The regular expression is applied case-sensitively on the value.
    pub fn remove_multivar(&mut self, name: &str, regexp: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the value of a boolean config variable.
    ///
    /// All config files will be looked into, in the order of their defined
    /// level. A higher level means a higher priority. The first occurrence of
    /// the variable will be returned here.
    pub fn get_bool(&self, name: &str) -> Result<bool, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the value of an integer config variable.
    ///
    /// All config files will be looked into, in the order of their defined
    /// level. A higher level means a higher priority. The first occurrence of
    /// the variable will be returned here.
    pub fn get_i32(&self, name: &str) -> Result<i32, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the value of an integer config variable.
    ///
    /// All config files will be looked into, in the order of their defined
    /// level. A higher level means a higher priority. The first occurrence of
    /// the variable will be returned here.
    pub fn get_i64(&self, name: &str) -> Result<i64, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the value of a string config variable.
    ///
    /// This is the same as `get_bytes` except that it may return `Err` if
    /// the bytes are not valid utf-8.
    ///
    /// For consistency reasons, this method can only be called on a [`snapshot`].
    /// An error will be returned otherwise.
    ///
    /// [`snapshot`]: `crate::Config::snapshot`
    pub fn get_str(&self, name: &str) -> Result<&str, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the value of a string config variable as a byte string.
    ///
    /// For consistency reasons, this method can only be called on a [`snapshot`].
    /// An error will be returned otherwise.
    ///
    /// [`snapshot`]: `crate::Config::snapshot`
    pub fn get_bytes(&self, name: &str) -> Result<&crate::BStr, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the value of a string config variable as an owned string.
    ///
    /// All config files will be looked into, in the order of their
    /// defined level. A higher level means a higher priority. The
    /// first occurrence of the variable will be returned here.
    ///
    /// An error will be returned if the config value is not valid utf-8.
    pub fn get_string(&self, name: &str) -> Result<String, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the value of a path config variable as an owned `PathBuf`.
    ///
    /// A leading '~' expands to the user's home directory.
    ///
    /// All config files will be looked into, in the order of their
    /// defined level. A higher level means a higher priority. The
    /// first occurrence of the variable will be returned here.
    pub fn get_path(&self, name: &str) -> Result<PathBuf, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the `ConfigEntry` for a config variable.
    pub fn get_entry(&self, name: &str) -> Result<ConfigEntry, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Iterate over all the config variables
    ///
    /// If `glob` is `Some`, then the iterator will only iterate over all
    /// variables whose name matches the pattern.
    ///
    /// The regular expression is applied case-sensitively on the normalized form of
    /// the variable name: the section and variable parts are lower-cased. The
    /// subsection is left unchanged.
    ///
    /// Due to lifetime restrictions, the returned value does not implement
    /// the standard [`Iterator`] trait. See [`ConfigEntries`] for more.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use askgit::Config;
    ///
    /// let cfg = Config::new().unwrap();
    ///
    /// let mut entries = cfg.entries(None).unwrap();
    /// while let Some(entry) = entries.next() {
    ///     let entry = entry.unwrap();
    ///     println!("{} => {}", entry.name().unwrap(), entry.value().unwrap());
    /// }
    /// ```
    pub fn entries(&self, glob: Option<&str>) -> Result<ConfigEntries, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Iterate over the values of a multivar
    ///
    /// If `regexp` is `Some`, then the iterator will only iterate over all
    /// values which match the pattern.
    ///
    /// The regular expression is applied case-sensitively on the normalized form of
    /// the variable name: the section and variable parts are lower-cased. The
    /// subsection is left unchanged.
    ///
    /// Due to lifetime restrictions, the returned value does not implement
    /// the standard [`Iterator`] trait. See [`ConfigEntries`] for more.
    pub fn multivar(&self, name: &str, regexp: Option<&str>) -> Result<ConfigEntries, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Open the global/XDG configuration file according to git's rules
    ///
    /// Git allows you to store your global configuration at `$HOME/.config` or
    /// `$XDG_CONFIG_HOME/git/config`. For backwards compatibility, the XDG file
    /// shouldn't be used unless the use has created it explicitly. With this
    /// function you'll open the correct one to write to.
    pub fn open_global(&mut self) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Build a single-level focused config object from a multi-level one.
    ///
    /// The returned config object can be used to perform get/set/delete
    /// operations on a single specific level.
    pub fn open_level(&self, level: ConfigLevel) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the value of a boolean config variable in the config file with the
    /// highest level (usually the local one).
    pub fn set_bool(&mut self, name: &str, value: bool) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the value of an integer config variable in the config file with the
    /// highest level (usually the local one).
    pub fn set_i32(&mut self, name: &str, value: i32) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the value of an integer config variable in the config file with the
    /// highest level (usually the local one).
    pub fn set_i64(&mut self, name: &str, value: i64) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the value of an multivar config variable in the config file with the
    /// highest level (usually the local one).
    ///
    /// The regular expression is applied case-sensitively on the value.
    pub fn set_multivar(&mut self, name: &str, regexp: &str, value: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the value of a string config variable in the config file with the
    /// highest level (usually the local one).
    pub fn set_str(&mut self, name: &str, value: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a snapshot of the configuration
    ///
    /// Create a snapshot of the current state of a configuration, which allows
    /// you to look into a consistent view of the configuration for looking up
    /// complex values (e.g. a remote, submodule).
    pub fn snapshot(&mut self) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Parse a string as a bool.
    ///
    /// Interprets "true", "yes", "on", 1, or any non-zero number as true.
    /// Interprets "false", "no", "off", 0, or an empty string as false.
    pub fn parse_bool<S: AsRef<crate::BStr>>(s: S) -> Result<bool, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Parse a string as an i32; handles suffixes like k, M, or G, and
    /// multiplies by the appropriate power of 1024.
    pub fn parse_i32<S: AsRef<crate::BStr>>(s: S) -> Result<i32, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Parse a string as an i64; handles suffixes like k, M, or G, and
    /// multiplies by the appropriate power of 1024.
    pub fn parse_i64<S: AsRef<crate::BStr>>(s: S) -> Result<i64, Error> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// A struct representing a certain entry owned by a `Config` instance.
///
/// An entry has a name, a value, and a level it applies to.
pub struct ConfigEntry {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl ConfigEntry {
    #[cfg(feature = "unstable-todo")]
    /// Gets the name of this entry.
    pub fn name(&self) -> Result<&str, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Gets the name of this entry as a byte string.
    pub fn name_bytes(&self) -> &crate::BStr {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Gets the value of this entry.
    ///
    /// # Panics
    ///
    /// Panics when no value is defined.
    pub fn value(&self) -> Result<&str, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Gets the value of this entry as a byte string.
    ///
    /// # Panics
    ///
    /// Panics when no value is defined.
    pub fn value_bytes(&self) -> &crate::BStr {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns `true` when a value is defined otherwise `false`.
    ///
    /// No value defined is a short-hand to represent a Boolean `true`.
    pub fn has_value(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Gets the configuration level of this entry.
    pub fn level(&self) -> ConfigLevel {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Depth of includes where this variable was found
    pub fn include_depth(&self) -> u32 {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// An iterator over the `ConfigEntry` values of a `Config` structure.
///
/// Due to lifetime restrictions, `ConfigEntries` does not implement the
/// standard [`Iterator`] trait. It provides a [`next`] function which only
/// allows access to one entry at a time. [`for_each`] is available as a
/// convenience function.
///
/// [`next`]: ConfigEntries::next
/// [`for_each`]: ConfigEntries::for_each
///
/// # Example
///
/// ```no_run
/// // Example of how to collect all entries.
/// use askgit::Config;
///
/// let config = Config::new()?;
/// let iter = config.entries(None)?;
/// let mut entries = Vec::new();
/// iter
///     .for_each(|entry| {
///         let name = entry.name().unwrap().to_string();
///         let value = entry.value().unwrap_or("").to_string();
///         entries.push((name, value))
///     })?;
/// for entry in &entries {
///     println!("{} = {}", entry.0, entry.1);
/// }
/// # Ok::<(), askgit::Error>(())
///
/// ```
pub struct ConfigEntries {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl ConfigEntries {
    #[cfg(feature = "unstable-todo")]
    /// Advances the iterator and returns the next value.
    ///
    /// Returns `None` when iteration is finished.
    #[allow(clippy::should_implement_trait, reason = "mirror the git2 API")]
    pub fn next(&mut self) -> Option<Result<&ConfigEntry, Error>> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Calls the given closure for each remaining entry in the iterator.
    pub fn for_each<F: FnMut(&ConfigEntry)>(self, f: F) -> Result<(), Error> {
        todo!()
    }
}
