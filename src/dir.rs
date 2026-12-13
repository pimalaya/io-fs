//! # Directory requests
//!
//! Directories to list, create with their parents, remove and flush.

use alloc::{string::String, vec::Vec};

use io_free::vocab::Request;

use crate::{FsError, path::FsKind};

/// One entry of a directory.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FsDirEntry {
    /// The entry's name, without its directory: its path is the directory's,
    /// `/` and this name.
    pub name: String,
    /// What the entry is, a symbolic link followed.
    pub kind: FsKind,
    /// Whether the entry itself is a symbolic link; unset for an entry gone
    /// before its kind was read.
    pub link: bool,
}

/// What [`FsDirRemove`] asks.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FsDirRemoveParams {
    /// The directory to remove.
    pub path: String,
    /// Whether everything inside goes with it; otherwise it must be empty.
    pub recursive: bool,
}

/// Lists a directory; replies with its entries, in no particular order,
/// without `.` and `..`.
pub enum FsDirRead {}

impl Request for FsDirRead {
    type Params = String;
    type Output<'a> = Result<Vec<FsDirEntry>, FsError>;
}

/// Creates a directory and its missing parents; one already there is no
/// failure, a file there is [`FsError::AlreadyExists`].
pub enum FsDirCreate {}

impl Request for FsDirCreate {
    type Params = String;
    type Output<'a> = Result<(), FsError>;
}

/// Removes a directory, empty or with everything inside.
pub enum FsDirRemove {}

impl Request for FsDirRemove {
    type Params = FsDirRemoveParams;
    type Output<'a> = Result<(), FsError>;
}

/// Flushes a directory to stable storage, so the names it holds survive a
/// power cut.
///
/// A host on a platform unable to flush a directory answers it done.
pub enum FsDirSync {}

impl Request for FsDirSync {
    type Params = String;
    type Output<'a> = Result<(), FsError>;
}
