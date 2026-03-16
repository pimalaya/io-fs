//! I/O-free coroutine to copy multiple filesystem files and/or
//! directories.

use std::path::PathBuf;

use log::{debug, trace};

use crate::{
    error::{FsError, FsResult},
    io::FsIo,
};

/// I/O-free coroutine to copy multiple filesystem files and/or
/// directories.
#[derive(Debug)]
pub struct Copy {
    sources: Option<(PathBuf, PathBuf)>,
}

impl Copy {
    /// Creates a new coroutine from the given file paths and
    /// contents.
    pub fn new(source: impl Into<PathBuf>, target: impl Into<PathBuf>) -> Self {
        Self {
            sources: Some((source.into(), target.into())),
        }
    }

    /// Makes the coroutine progress.
    pub fn resume(&mut self, arg: Option<FsIo>) -> FsResult {
        let Some(arg) = arg else {
            let Some(sources) = self.sources.take() else {
                return FsResult::Err(FsError::MissingInput);
            };

            trace!("wants I/O to copy files");
            return FsResult::Io(FsIo::Copy(Err(sources)));
        };

        debug!("resume after copying files");

        let FsIo::Copy(io) = arg else {
            let err = FsError::InvalidArgument("copy output", arg);
            return FsResult::Err(err);
        };

        match io {
            Ok(()) => FsResult::Ok(()),
            Err(path) => FsResult::Io(FsIo::Copy(Err(path))),
        }
    }
}
