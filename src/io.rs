//! Filesystem input and output.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};

/// Filesystem input emitted by [coroutines] and processed by
/// [runtimes].
///
/// Represents all the possible operations that a filesystem coroutine
/// can ask for. Runtimes must handle all variants and return a
/// matching [`FsOutput`].
///
/// [coroutines]: crate::coroutines
/// [runtimes]: crate::runtimes
#[derive(Clone, Debug)]
pub enum FsInput {
    /// Request to copy one or more files or directories.
    Copy { pairs: Vec<(String, String)> },
    /// Request to create one or more directories.
    DirCreate { paths: BTreeSet<String> },
    /// Request to read all entries inside one or more directories.
    DirRead { paths: BTreeSet<String> },
    /// Request to remove one or more directories and all their
    /// contents.
    DirRemove { paths: BTreeSet<String> },
    /// Request to create one or more files.
    FileCreate { files: BTreeMap<String, Vec<u8>> },
    /// Request to read the contents of one or more files.
    FileRead { paths: BTreeSet<String> },
    /// Request to remove one or more files.
    FileRemove { paths: BTreeSet<String> },
    /// Request to rename or move each `(from, to)` pair.
    Rename { pairs: Vec<(String, String)> },
}

/// Filesystem output returned by [runtimes] after processing a
/// [`FsInput`].
///
/// Each variant corresponds to the matching [`FsInput`] variant and
/// carries the data produced by the I/O operation, if any.
///
/// [runtimes]: crate::runtimes
#[derive(Clone, Debug)]
pub enum FsOutput {
    /// Response to a [`FsInput::Copy`] request.
    Copy,
    /// Response to a [`FsInput::DirCreate`] request.
    DirCreate,
    /// Response to a [`FsInput::DirRead`] request.
    DirRead {
        /// Map of directory path to the set of entry paths found
        /// inside it.
        entries: BTreeMap<String, BTreeSet<String>>,
    },
    /// Response to a [`FsInput::DirRemove`] request.
    DirRemove,
    /// Response to a [`FsInput::FileCreate`] request.
    FileCreate,
    /// Response to a [`FsInput::FileRead`] request.
    FileRead {
        /// Map of path to raw file contents.
        contents: BTreeMap<String, Vec<u8>>,
    },
    /// Response to a [`FsInput::FileRemove`] request.
    FileRemove,
    /// Response to a [`FsInput::Rename`] request.
    Rename,
}
