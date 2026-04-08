//! I/O-free coroutine to remove one or more filesystem directories.

use alloc::{
    collections::BTreeSet,
    string::{String, ToString},
};
use core::mem;

use log::{debug, trace};
use thiserror::Error;

use crate::io::{FsInput, FsOutput};

/// Error emitted by the [`FsDirRemove`] coroutine.
#[derive(Clone, Debug, Error)]
pub enum FsDirRemoveError {
    #[error("Invalid dir remove arg: {0:?}")]
    InvalidArg(FsOutput),
}

/// Result emitted on each step of the [`FsDirRemove`] coroutine.
#[derive(Clone, Debug)]
pub enum FsDirRemoveResult {
    /// The coroutine has successfully terminated its progression.
    Ok,
    /// A filesystem I/O needs to be performed to make the coroutine
    /// progress.
    Io(FsInput),
    /// The coroutine encountered an unrecoverable error.
    Err(FsDirRemoveError),
}

/// I/O-free coroutine to remove one or more filesystem directories
/// and all their contents.
#[derive(Debug)]
pub struct FsDirRemove {
    paths: BTreeSet<String>,
}

impl FsDirRemove {
    /// Creates a new coroutine that will remove all given directory
    /// paths and their contents.
    pub fn new(paths: impl IntoIterator<Item = impl ToString>) -> Self {
        Self {
            paths: paths.into_iter().map(|p| p.to_string()).collect(),
        }
    }

    /// Makes the directory removal progress.
    pub fn resume(&mut self, arg: Option<FsOutput>) -> FsDirRemoveResult {
        match arg {
            None => {
                let paths = mem::take(&mut self.paths);
                trace!("wants filesystem I/O to remove {} directories", paths.len());
                FsDirRemoveResult::Io(FsInput::DirRemove { paths })
            }
            Some(FsOutput::DirRemove) => {
                debug!("resume after removing directories");
                FsDirRemoveResult::Ok
            }
            Some(output) => {
                let err = FsDirRemoveError::InvalidArg(output);
                FsDirRemoveResult::Err(err)
            }
        }
    }
}
