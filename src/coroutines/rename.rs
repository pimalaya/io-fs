//! I/O-free coroutine to rename or move filesystem files and
//! directories.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use core::mem;

use log::{debug, trace};
use thiserror::Error;

use crate::io::{FsInput, FsOutput};

/// Error emitted by the [`FsRename`] coroutine.
#[derive(Clone, Debug, Error)]
pub enum FsRenameError {
    #[error("Invalid rename arg: {0:?}")]
    InvalidArg(FsOutput),
}

/// Result emitted on each step of the [`FsRename`] coroutine.
#[derive(Clone, Debug)]
pub enum FsRenameResult {
    /// The coroutine has successfully terminated its progression.
    Ok,
    /// A filesystem I/O needs to be performed to make the coroutine
    /// progress.
    Io(FsInput),
    /// The coroutine encountered an unrecoverable error.
    Err(FsRenameError),
}

/// I/O-free coroutine to rename or move one or more filesystem files
/// and/or directories.
#[derive(Debug)]
pub struct FsRename {
    pairs: Vec<(String, String)>,
}

impl FsRename {
    /// Creates a new coroutine that will rename each `(from, to)`
    /// pair.
    pub fn new(pairs: impl IntoIterator<Item = (impl ToString, impl ToString)>) -> Self {
        Self {
            pairs: pairs
                .into_iter()
                .map(|(from, to)| (from.to_string(), to.to_string()))
                .collect(),
        }
    }

    /// Makes the rename progress.
    pub fn resume(&mut self, arg: Option<FsOutput>) -> FsRenameResult {
        match arg {
            None => {
                let pairs = mem::take(&mut self.pairs);
                trace!("wants filesystem I/O to rename {} path(s)", pairs.len());
                FsRenameResult::Io(FsInput::Rename { pairs })
            }
            Some(FsOutput::Rename) => {
                debug!("resume after renaming");
                FsRenameResult::Ok
            }
            Some(output) => {
                let err = FsRenameError::InvalidArg(output);
                FsRenameResult::Err(err)
            }
        }
    }
}
