//! Collection of I/O-free, resumable and composable filesystem state
//! machines.
//!
//! Coroutines emit [`FsInput`] requests that need to be processed by
//! [runtimes] in order to continue their progression.
//!
//! [`FsInput`]: crate::io::FsInput
//! [runtimes]: crate::runtimes

pub mod copy;
pub mod dir_create;
pub mod dir_read;
pub mod dir_remove;
pub mod file_create;
pub mod file_read;
pub mod file_remove;
pub mod rename;
