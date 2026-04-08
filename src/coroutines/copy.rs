//! I/O-free coroutine to copy filesystem files or directories.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use core::mem;

use log::{debug, trace};
use thiserror::Error;

use crate::io::{FsInput, FsOutput};

/// Error emitted by the [`FsCopy`] coroutine.
#[derive(Clone, Debug, Error)]
pub enum FsCopyError {
    #[error("Invalid copy arg: {0:?}")]
    InvalidArg(FsOutput),
}

/// Result emitted on each step of the [`FsCopy`] coroutine.
#[derive(Clone, Debug)]
pub enum FsCopyResult {
    /// The coroutine has successfully terminated its progression.
    Ok,
    /// A filesystem I/O needs to be performed to make the coroutine
    /// progress.
    Io(FsInput),
    /// The coroutine encountered an unrecoverable error.
    Err(FsCopyError),
}

/// I/O-free coroutine to copy one or more filesystem files or
/// directories.
#[derive(Debug)]
pub struct FsCopy {
    pairs: Vec<(String, String)>,
}

impl FsCopy {
    /// Creates a new coroutine that will copy each `(source, target)`
    /// pair.
    pub fn new(pairs: impl IntoIterator<Item = (impl ToString, impl ToString)>) -> Self {
        Self {
            pairs: pairs
                .into_iter()
                .map(|(source, target)| (source.to_string(), target.to_string()))
                .collect(),
        }
    }

    /// Makes the copy progress.
    pub fn resume(&mut self, arg: Option<FsOutput>) -> FsCopyResult {
        match arg {
            None => {
                let pairs = mem::take(&mut self.pairs);
                trace!("wants filesystem I/O to copy {} path(s)", pairs.len());
                FsCopyResult::Io(FsInput::Copy { pairs })
            }
            Some(FsOutput::Copy) => {
                debug!("resume after copying");
                FsCopyResult::Ok
            }
            Some(output) => {
                let err = FsCopyError::InvalidArg(output);
                FsCopyResult::Err(err)
            }
        }
    }
}
