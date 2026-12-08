#[cfg(feature = "unstable-todo")]
use std::io;

#[cfg(feature = "unstable-todo")]
use crate::Error;
#[cfg(feature = "unstable-todo")]
use crate::ObjectType;
#[cfg(feature = "unstable-todo")]
use crate::Oid;

#[cfg(feature = "unstable-todo")]
/// A structure to represent a git object database
pub struct Odb {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Odb {
    #[cfg(feature = "unstable-todo")]
    /// Creates an object database without any backends,
    /// with a specific object format.
    pub fn new(format: crate::ObjectFormat) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create object database reading stream.
    ///
    /// Note that most backends do not support streaming reads because they store their objects as compressed/delta'ed blobs.
    /// If the backend does not support streaming reads, use the `read` method instead.
    pub fn reader(&self, oid: Oid) -> Result<(OdbReader, usize, ObjectType), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create object database writing stream.
    ///
    /// The type and final length of the object must be specified when opening the stream.
    /// If the backend does not support streaming writes, use the `write` method instead.
    pub fn writer(&self, size: usize, obj_type: ObjectType) -> Result<OdbWriter, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Iterate over all objects in the object database.s
    pub fn foreach<C>(&self, callback: C) -> Result<(), Error>
    where
        C: FnMut(&Oid) -> bool,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Read an object from the database.
    pub fn read(&self, oid: Oid) -> Result<OdbObject, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Reads the header of an object from the database
    /// without reading the full content.
    pub fn read_header(&self, oid: Oid) -> Result<(usize, ObjectType), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Write an object to the database.
    pub fn write(&self, kind: ObjectType, data: &[u8]) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create stream for writing a pack file to the ODB
    pub fn packwriter<'cb>(&self) -> Result<OdbPackwriter<'cb>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Checks if the object database has an object, with extended flags.
    pub fn exists(&self, oid: Oid, flags: crate::OdbLookupFlags) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Potentially finds an object that starts with the given prefix.
    pub fn exists_prefix(&self, short_oid: Oid, len: usize) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Refresh the object database.
    /// This should never be needed, and is
    /// provided purely for convenience.
    /// The object database will automatically
    /// refresh when an object is not found when
    /// requested.
    pub fn refresh(&self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Adds an alternate disk backend to the object database.
    pub fn add_disk_alternate(&self, path: &str) -> Result<(), Error> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// An object from the Object Database.
pub struct OdbObject {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl OdbObject {
    #[cfg(feature = "unstable-todo")]
    /// Get the object type.
    pub fn kind(&self) -> ObjectType {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the object size.
    #[allow(clippy::len_without_is_empty, reason = "mirror the git2 API")]
    pub fn len(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the object data.
    pub fn data(&self) -> &[u8] {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the object id.
    pub fn id(&self) -> Oid {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// A structure to represent a git ODB rstream
pub struct OdbReader {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl io::Read for OdbReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// A structure to represent a git ODB wstream
pub struct OdbWriter {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl OdbWriter {
    #[cfg(feature = "unstable-todo")]
    /// Finish writing to an ODB stream
    ///
    /// This method can be used to finalize writing object to the database and get an identifier.
    /// The object will take its final name and will be available to the odb.
    /// This method will fail if the total number of received bytes differs from the size declared with `odb_writer()`
    /// Attempting write after finishing will be ignored.
    pub fn finalize(&mut self) -> Result<Oid, Error> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl io::Write for OdbWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        todo!()
    }

    fn flush(&mut self) -> io::Result<()> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// A stream to write a packfile to the ODB
pub struct OdbPackwriter<'cb> {
    _private: std::marker::PhantomData<Box<dyn FnMut() + 'cb>>,
}

#[cfg(feature = "unstable-todo")]
impl<'cb> OdbPackwriter<'cb> {
    #[cfg(feature = "unstable-todo")]
    /// Finish writing the packfile
    pub fn commit(&mut self) -> Result<i32, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The callback through which progress is monitored. Be aware that this is
    /// called inline, so performance may be affected.
    pub fn progress<F>(&mut self, cb: F) -> &mut Self
    where
        F: FnMut(crate::Progress) -> bool + 'cb,
    {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl io::Write for OdbPackwriter<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        todo!()
    }

    fn flush(&mut self) -> io::Result<()> {
        todo!()
    }
}
