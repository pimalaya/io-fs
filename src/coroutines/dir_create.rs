//! I/O-free coroutine to create one or more filesystem directories.

use alloc::{
    collections::BTreeSet,
    string::{String, ToString},
};
use core::mem;

use log::{debug, trace};
use thiserror::Error;

use crate::io::{FsInput, FsOutput};

/// Error emitted by the [`FsDirCreate`] coroutine.
#[derive(Clone, Debug, Error)]
pub enum FsDirCreateError {
    #[error("Invalid dir create arg: {0:?}")]
    InvalidArg(FsOutput),
}

/// Result emitted on each step of the [`FsDirCreate`] coroutine.
#[derive(Clone, Debug)]
pub enum FsDirCreateResult {
    /// The coroutine has successfully terminated its progression.
    Ok,
    /// A filesystem I/O needs to be performed to make the coroutine
    /// progress.
    Io(FsInput),
    /// The coroutine encountered an unrecoverable error.
    Err(FsDirCreateError),
}

/// I/O-free coroutine to create one or more filesystem directories.
#[derive(Debug)]
pub struct FsDirCreate {
    paths: BTreeSet<String>,
}

impl FsDirCreate {
    /// Creates a new coroutine that will create all given directory
    /// paths.
    pub fn new(paths: impl IntoIterator<Item = impl ToString>) -> Self {
        Self {
            paths: paths.into_iter().map(|p| p.to_string()).collect(),
        }
    }

    /// Makes the directory creation progress.
    pub fn resume(&mut self, arg: Option<FsOutput>) -> FsDirCreateResult {
        match arg {
            None => {
                let paths = mem::take(&mut self.paths);
                trace!("wants filesystem I/O to create {} directories", paths.len());
                FsDirCreateResult::Io(FsInput::DirCreate { paths })
            }
            Some(FsOutput::DirCreate) => {
                debug!("resume after creating directories");
                FsDirCreateResult::Ok
            }
            Some(output) => {
                let err = FsDirCreateError::InvalidArg(output);
                FsDirCreateResult::Err(err)
            }
        }
    }
}
