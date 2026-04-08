//! I/O-free coroutine to read the contents of one or more filesystem
//! files.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::{String, ToString},
    vec::Vec,
};
use core::mem;

use log::{debug, trace};
use thiserror::Error;

use crate::io::{FsInput, FsOutput};

/// Error emitted by the [`FsFileRead`] coroutine.
#[derive(Clone, Debug, Error)]
pub enum FsFileReadError {
    #[error("Invalid file read arg: {0:?}")]
    InvalidArg(FsOutput),
}

/// Result emitted on each step of the [`FsFileRead`] coroutine.
#[derive(Clone, Debug)]
pub enum FsFileReadResult {
    /// The coroutine has successfully terminated its progression.
    Ok(BTreeMap<String, Vec<u8>>),
    /// A filesystem I/O needs to be performed to make the coroutine
    /// progress.
    Io(FsInput),
    /// The coroutine encountered an unrecoverable error.
    Err(FsFileReadError),
}

/// I/O-free coroutine to read the raw contents of one or more
/// filesystem files.
#[derive(Debug)]
pub struct FsFileRead {
    paths: BTreeSet<String>,
}

impl FsFileRead {
    /// Creates a new coroutine that will read all given file paths.
    pub fn new(paths: impl IntoIterator<Item = impl ToString>) -> Self {
        Self {
            paths: paths.into_iter().map(|p| p.to_string()).collect(),
        }
    }

    /// Makes the file read progress.
    pub fn resume(&mut self, arg: Option<FsOutput>) -> FsFileReadResult {
        match arg {
            None => {
                let paths = mem::take(&mut self.paths);
                trace!("wants filesystem I/O to read {} files", paths.len());
                FsFileReadResult::Io(FsInput::FileRead { paths })
            }
            Some(FsOutput::FileRead { contents }) => {
                debug!("resume after reading files");
                FsFileReadResult::Ok(contents)
            }
            Some(output) => {
                let err = FsFileReadError::InvalidArg(output);
                FsFileReadResult::Err(err)
            }
        }
    }
}
