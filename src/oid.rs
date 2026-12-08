#[cfg(feature = "unstable-todo")]
use std::fmt;

#[cfg(feature = "unstable-todo")]
use crate::Error;

#[cfg(feature = "unstable-todo")]
/// Unique identity of any object (commit, tree, blob, tag).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Oid {
    _format: ObjectFormat,
    _id: [u8; 32],
}

#[cfg(feature = "unstable-todo")]
impl Oid {
    /// An all-zero SHA1 OID.
    pub const ZERO_SHA1: Self = Self {
        _format: ObjectFormat::Sha1,
        _id: [0; 32],
    };

    /// An all-zero SHA256 OID.
    pub const ZERO_SHA256: Self = Self {
        _format: ObjectFormat::Sha256,
        _id: [0; 32],
    };

    #[cfg(feature = "unstable-todo")]
    /// Parses a hex-formatted object id with a specific object format.
    ///
    /// # Errors
    ///
    /// Returns an error if the string is
    ///
    /// * is empty
    /// * is longer than 40 hex with SHA1 object format
    /// * is longer than 64 hex with SHA256 object format
    /// * contains any non-hex characters
    pub fn from_str(s: &str, format: ObjectFormat) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Parse a raw object id into an Oid structure.
    ///
    /// If the array given is not 20 bytes in length, an error is returned.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Hashes the provided data as an object of the provided type,
    /// with a specific object format.
    pub fn hash_object(
        kind: crate::ObjectType,
        bytes: &[u8],
        format: ObjectFormat,
    ) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Hashes the content of a file as an object of the provided type,
    /// with a specific object format.
    pub fn hash_file<P: AsRef<std::path::Path>>(
        kind: crate::ObjectType,
        path: P,
        format: ObjectFormat,
    ) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// View this OID as a byte-slice in its logical length:
    /// 20 bytes for SHA1, 32 bytes for SHA256.
    pub fn as_bytes(&self) -> &[u8] {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Test if this OID is all zeros.
    pub fn is_zero(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the [`ObjectFormat`] of this OID.
    ///
    /// Without the `unstable-sha256` feature, this always returns
    /// [`ObjectFormat::Sha1`].
    pub fn object_format(&self) -> ObjectFormat {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl fmt::Display for Oid {
    /// Hex-encode this Oid into a formatter.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl std::str::FromStr for Oid {
    type Err = Error;

    /// Parse a hex-formatted object id into an Oid structure.
    ///
    /// This always parses as SHA1.
    /// Use [`Oid::from_str`] for format-aware parsing.
    ///
    /// # Errors
    ///
    /// Returns an error if the string is empty, is longer than 40 hex
    /// characters, or contains any non-hex characters.
    fn from_str(s: &str) -> Result<Self, Error> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl AsRef<[u8]> for Oid {
    fn as_ref(&self) -> &[u8] {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Object ID format (hash algorithm).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ObjectFormat {
    /// SHA1 object format (20-byte object IDs)
    Sha1,
    /// SHA256 object format (32-byte object IDs)
    Sha256,
}

#[cfg(feature = "unstable-todo")]
impl ObjectFormat {
    #[cfg(feature = "unstable-todo")]
    /// Convert an object format to its string representation.
    pub fn str(&self) -> &'static str {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl fmt::Display for ObjectFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}
