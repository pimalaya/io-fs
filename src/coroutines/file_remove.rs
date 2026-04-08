//! I/O-free coroutine to remove one or more filesystem files.

use alloc::{
    collections::BTreeSet,
    string::{String, ToString},
};
use core::mem;

use log::{debug, trace};
use thiserror::Error;

use crate::io::{FsInput, FsOutput};

/// Error emitted by the [`FsFileRemove`] coroutine.
#[derive(Clone, Debug, Error)]
pub enum FsFileRemoveError {
    #[error("Invalid file remove arg: {0:?}")]
    InvalidArg(FsOutput),
}

/// Result emitted on each step of the [`FsFileRemove`] coroutine.
#[derive(Clone, Debug)]
pub enum FsFileRemoveResult {
    /// The coroutine has successfully terminated its progression.
    Ok,
    /// A filesystem I/O needs to be performed to make the coroutine
    /// progress.
    Io(FsInput),
    /// The coroutine encountered an unrecoverable error.
    Err(FsFileRemoveError),
}

/// I/O-free coroutine to remove one or more filesystem files.
#[derive(Debug)]
pub struct FsFileRemove {
    paths: BTreeSet<String>,
}

impl FsFileRemove {
    /// Creates a new coroutine that will remove all given file paths.
    pub fn new(paths: impl IntoIterator<Item = impl ToString>) -> Self {
        Self {
            paths: paths.into_iter().map(|p| p.to_string()).collect(),
        }
    }

    /// Makes the file removal progress.
    pub fn resume(&mut self, arg: Option<FsOutput>) -> FsFileRemoveResult {
        match arg {
            None => {
                let paths = mem::take(&mut self.paths);
                trace!("wants filesystem I/O to remove {} files", paths.len());
                FsFileRemoveResult::Io(FsInput::FileRemove { paths })
            }
            Some(FsOutput::FileRemove) => {
                debug!("resume after removing files");
                FsFileRemoveResult::Ok
            }
            Some(output) => {
                let err = FsFileRemoveError::InvalidArg(output);
                FsFileRemoveResult::Err(err)
            }
        }
    }
}
