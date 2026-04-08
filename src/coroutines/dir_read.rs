//! I/O-free coroutine to read entries inside filesystem directories.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::{String, ToString},
};
use core::mem;

use log::{debug, trace};
use thiserror::Error;

use crate::io::{FsInput, FsOutput};

/// Error emitted by the [`FsDirRead`] coroutine.
#[derive(Clone, Debug, Error)]
pub enum FsDirReadError {
    #[error("Invalid dir read arg: {0:?}")]
    InvalidArg(FsOutput),
}

/// Result emitted on each step of the [`FsDirRead`] coroutine.
#[derive(Clone, Debug)]
pub enum FsDirReadResult {
    /// The coroutine has successfully terminated its progression.
    Ok(BTreeMap<String, BTreeSet<String>>),
    /// A filesystem I/O needs to be performed to make the coroutine
    /// progress.
    Io(FsInput),
    /// The coroutine encountered an unrecoverable error.
    Err(FsDirReadError),
}

/// I/O-free coroutine to read all entries inside one or more
/// filesystem directories.
#[derive(Debug)]
pub struct FsDirRead {
    paths: BTreeSet<String>,
}

impl FsDirRead {
    /// Creates a new coroutine that will read entries inside each of
    /// the given directory paths.
    pub fn new(paths: impl IntoIterator<Item = impl ToString>) -> Self {
        Self {
            paths: paths.into_iter().map(|p| p.to_string()).collect(),
        }
    }

    /// Makes the directory read progress.
    pub fn resume(&mut self, arg: Option<FsOutput>) -> FsDirReadResult {
        match arg {
            None => {
                let paths = mem::take(&mut self.paths);
                trace!("wants filesystem I/O to read {} directories", paths.len());
                FsDirReadResult::Io(FsInput::DirRead { paths })
            }
            Some(FsOutput::DirRead { entries }) => {
                debug!("resume after reading directories");
                FsDirReadResult::Ok(entries)
            }
            Some(output) => {
                let err = FsDirReadError::InvalidArg(output);
                FsDirReadResult::Err(err)
            }
        }
    }
}
