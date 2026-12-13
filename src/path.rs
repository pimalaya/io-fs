//! # Path requests
//!
//! Paths to rename, inspect and resolve, whatever they lead to.

use core::{fmt, str, time::Duration};

use alloc::{string::String, vec::Vec};

use io_free::vocab::Request;

use crate::FsError;

/// A path as the host's platform spells it, any path included: the bytes
/// of std's `OsStr::as_encoded_bytes`, a Unix path's own bytes, WTF-8 on
/// Windows.
///
/// A path that is UTF-8 is the text path every other request carries, the
/// same to every host. One that is not names a file only to a host of the
/// platform it came from, such as a path given on its command line.
#[derive(Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FsPath(pub Vec<u8>);

impl FsPath {
    /// The path as text, `None` when it is not UTF-8.
    pub fn to_str(&self) -> Option<&str> {
        str::from_utf8(&self.0).ok()
    }
}

impl From<String> for FsPath {
    fn from(path: String) -> Self {
        Self(path.into_bytes())
    }
}

impl From<&String> for FsPath {
    fn from(path: &String) -> Self {
        Self(path.as_bytes().to_vec())
    }
}

impl From<&str> for FsPath {
    fn from(path: &str) -> Self {
        Self(path.as_bytes().to_vec())
    }
}

impl PartialEq<str> for FsPath {
    fn eq(&self, path: &str) -> bool {
        self.0 == path.as_bytes()
    }
}

impl PartialEq<&str> for FsPath {
    fn eq(&self, path: &&str) -> bool {
        self.0 == path.as_bytes()
    }
}

/// Shows the path as text, U+FFFD in place of each byte sequence that is
/// not UTF-8.
impl fmt::Display for FsPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for chunk in self.0.utf8_chunks() {
            f.write_str(chunk.valid())?;

            if !chunk.invalid().is_empty() {
                f.write_str("\u{FFFD}")?;
            }
        }

        Ok(())
    }
}

/// What a path is, symbolic links followed.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum FsKind {
    /// A regular file.
    File,
    /// A directory.
    Dir,
    /// Anything else: a socket, a device, a pipe.
    Other,
    /// Nothing: a symbolic link to nothing, or a directory entry gone
    /// between its listing and the reading of its kind.
    Missing,
}

/// What a path's metadata says, symbolic links followed.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct FsMeta {
    /// What the path is, never [`FsKind::Missing`]: a missing path fails
    /// with [`FsError::NotFound`].
    pub kind: FsKind,
    /// The length in bytes.
    pub len: u64,
    /// The last modification since the Unix epoch; `None` where the
    /// platform gives none, or before the epoch.
    pub modified: Option<Duration>,
    /// The inode number, 0 where the platform has none.
    pub inode: u64,
}

/// The two paths of [`FsPathRename`] and
/// [`FsFileCopy`](crate::file::FsFileCopy).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FsPathPair {
    /// The path the request starts from.
    pub from: String,
    /// The path it ends at.
    pub to: String,
}

/// Renames a file or a directory, replacing a file at the new path in one
/// step where the platform does (POSIX `rename`).
///
/// Both paths are on one filesystem: across two, the host fails it.
pub enum FsPathRename {}

impl Request for FsPathRename {
    type Params = FsPathPair;
    type Output<'a> = Result<(), FsError>;
}

/// Reads a path's metadata, symbolic links followed: also whether it exists,
/// and as what.
pub enum FsPathMeta {}

impl Request for FsPathMeta {
    type Params = FsPath;
    type Output<'a> = Result<FsMeta, FsError>;
}

/// Resolves a path to its absolute form, every symbolic link, `.` and `..`
/// resolved; replies with it.
///
/// Tells two paths to one directory from two directories, against link
/// cycles.
pub enum FsPathCanonicalize {}

impl Request for FsPathCanonicalize {
    type Params = String;
    type Output<'a> = Result<String, FsError>;
}
