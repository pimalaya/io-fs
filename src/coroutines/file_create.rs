//! I/O-free coroutine to create one or more filesystem files.

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    vec::Vec,
};
use core::mem;

use log::{debug, trace};
use thiserror::Error;

use crate::io::{FsInput, FsOutput};

/// Error emitted by the [`FsFileCreate`] coroutine.
#[derive(Clone, Debug, Error)]
pub enum FsFileCreateError {
    #[error("Invalid file create arg: {0:?}")]
    InvalidArg(FsOutput),
}

/// Result emitted on each step of the [`FsFileCreate`] coroutine.
#[derive(Clone, Debug)]
pub enum FsFileCreateResult {
    /// The coroutine has successfully terminated its progression.
    Ok,
    /// A filesystem I/O needs to be performed to make the coroutine
    /// progress.
    Io(FsInput),
    /// The coroutine encountered an unrecoverable error.
    Err(FsFileCreateError),
}

/// I/O-free coroutine to create one or more filesystem files.
#[derive(Debug)]
pub struct FsFileCreate {
    files: BTreeMap<String, Vec<u8>>,
}

impl FsFileCreate {
    /// Creates a new coroutine that will create all given files with
    /// their respective contents.
    pub fn new(
        files: impl IntoIterator<Item = (impl ToString, impl IntoIterator<Item = u8>)>,
    ) -> Self {
        Self {
            files: files
                .into_iter()
                .map(|(path, contents)| (path.to_string(), contents.into_iter().collect()))
                .collect(),
        }
    }

    /// Makes the file creation progress.
    pub fn resume(&mut self, arg: Option<FsOutput>) -> FsFileCreateResult {
        match arg {
            None => {
                let files = mem::take(&mut self.files);
                trace!("wants filesystem I/O to create {} files", files.len());
                FsFileCreateResult::Io(FsInput::FileCreate { files })
            }
            Some(FsOutput::FileCreate) => {
                debug!("resume after creating files");
                FsFileCreateResult::Ok
            }
            Some(output) => {
                let err = FsFileCreateError::InvalidArg(output);
                FsFileCreateResult::Err(err)
            }
        }
    }
}
