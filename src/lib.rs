#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

//! # io-fs
//!
//! The filesystem requests of [io-free] coroutines: files, directories and
//! paths, one path per request, shared by every filesystem crate (Maildir,
//! vdir, mbox). The requests only: a host performs them (io-fs-std, say),
//! a layer may answer them as a coroutine (an in-memory tree in a test).
//!
//! The requests live in [`file`](mod@file), [`dir`] and [`path`]; this
//! module holds their error, the [`Fs`] group and the slot [`FsSlot`], so
//! one module serves the filesystem. A coroutine asks them through
//! [`FsAsk`] on its [`Io`] token, bound by the requests it needs
//! ([`FsIo`], or [`Yields`]).
//!
//! ## Paths
//!
//! A path is a `String` of `/`-separated components, which the host passes
//! to its filesystem as is (std takes `/` on Windows too). Text, because a
//! coroutine composes names as text, and every host (Unix bytes, Windows
//! UTF-16, a remote store) then gets the same path.
//!
//! The cost: a name that is not UTF-8 cannot be named. [`FsDirRead`] lists
//! it with U+FFFD in place of the invalid bytes, and a request naming that
//! lossy name reaches the file having it, if any, never the entry listed.
//!
//! Two requests reach paths given by the user, such as a configuration
//! file named on the command line, and take any path of the host's
//! platform ([`FsPath`]): [`FsFileRead`] and [`FsPathMeta`]. A text path
//! converts into one as is.
//!
//! ## What is not here
//!
//! Locks are the protocol's own requests, as anything one format alone
//! needs. The clock, randomness and the process's identity are given to the
//! coroutine, or asked through io-time and io-random.
//!
//! ## Failures
//!
//! Every reply is a `Result` over [`FsError`]. A missing path is
//! [`FsError::NotFound`], never an empty reply, so a coroutine tells a
//! missing directory from an empty one. Every request is [`Fallible`] with
//! it, so a host or a layer fails any of them with [`Answer::fail`].
//!
//! ## Hosts
//!
//! A host matches the group's sum ([`FsYield`]) or a vocabulary embedding
//! it (`Fs(group io_fs::fs_group)`), and answers with [`Answer::reply`].
//!
//! ## Layers
//!
//! Every request passes one level down ([`Forward`]), its reply going up as
//! is, so the group's sum forwards from any vocabulary embedding it.
//!
//! [io-free]: https://docs.rs/io-free
//! [`Answer::fail`]: io_free::pump::Answer::fail
//! [`Answer::reply`]: io_free::pump::Answer::reply
//! [`Fallible`]: io_free::vocab::Fallible
//! [`Forward`]: io_free::forward::Forward
//! [`Io`]: io_free::io::Io
//! [`Yields`]: io_free::vocab::Yields

extern crate alloc;

pub mod dir;
pub mod file;
pub mod path;

use core::{error::Error, fmt, future::Future};

use alloc::{string::String, sync::Arc, vec::Vec};

use io_free::{
    buffer::HostBuffers,
    driver::Yielding,
    forward::{Forward, owned},
    io::{AsIs, Io},
    pump::Answer,
    slot::Route,
    vocab,
    vocab::{Fallible, Vocab, Yields},
};

use crate::{
    dir::{FsDirCreate, FsDirEntry, FsDirRead, FsDirRemove, FsDirRemoveParams, FsDirSync},
    file::{
        FsFileCopy, FsFileRead, FsFileReadRange, FsFileReadRangeParams, FsFileRemove, FsFileSync,
        FsFileTruncate, FsFileTruncateParams, FsFileWrite, FsFileWriteParams, FsFileWriteRange,
        FsFileWriteRangeParams,
    },
    path::{FsMeta, FsPath, FsPathCanonicalize, FsPathMeta, FsPathPair, FsPathRename},
};

/// The future of a filesystem request whose reply is handed over as is.
pub type FsYielding<V, Q, T> = Yielding<V, Q, AsIs<Result<T, FsError>>>;

/// The slot of every filesystem request: files, directories and paths.
pub enum FsSlot {}

/// Why a filesystem request failed.
///
/// A release may add a variant: match it with a wildcard arm.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum FsError {
    /// Nothing is at the path, or a parent is missing (a file where a
    /// directory is expected counts as missing).
    ///
    /// A directory renamed over a file is no missing path: it fails with
    /// [`FsError::Failed`].
    NotFound,
    /// Something is at the path already: a file created new, a directory
    /// over a file.
    AlreadyExists,
    /// The host may not read or change the path.
    PermissionDenied,
    /// The path no longer leads to the file the host holds open at it,
    /// renamed, removed or replaced: nothing was read or written.
    ///
    /// Only a host holding files open across requests, for a lock, answers
    /// it: a write the lock no longer covers stops there.
    Replaced,
    /// The host interrupted the request: the coroutine stops at once.
    Interrupted,
    /// The host's own error, whole: it is this error's source.
    Failed(Arc<dyn Error + Send + Sync>),
}

impl FsError {
    /// Wraps the host's own error, keeping its source chain.
    pub fn failed(err: impl Error + Send + Sync + 'static) -> Self {
        Self::Failed(Arc::new(err))
    }
}

impl fmt::Display for FsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("Path not found"),
            Self::AlreadyExists => f.write_str("Path already exists"),
            Self::PermissionDenied => f.write_str("Permission denied on path"),
            Self::Replaced => f.write_str("Path no longer leads to the file held at it"),
            Self::Interrupted => f.write_str("Filesystem request interrupted by the host"),
            Self::Failed(_) => f.write_str("Filesystem request failed"),
        }
    }
}

impl Error for FsError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Failed(err) => Some(&**err),
            _ => None,
        }
    }
}

/// Every filesystem request: what a host with a filesystem answers.
pub trait FsIo:
    Yields<FsFileRead>
    + Yields<FsFileWrite>
    + Yields<FsFileReadRange>
    + Yields<FsFileWriteRange>
    + Yields<FsFileTruncate>
    + Yields<FsFileRemove>
    + Yields<FsFileCopy>
    + Yields<FsFileSync>
    + Yields<FsDirRead>
    + Yields<FsDirCreate>
    + Yields<FsDirRemove>
    + Yields<FsDirSync>
    + Yields<FsPathRename>
    + Yields<FsPathMeta>
    + Yields<FsPathCanonicalize>
{
}

impl<V> FsIo for V where
    V: Yields<FsFileRead>
        + Yields<FsFileWrite>
        + Yields<FsFileReadRange>
        + Yields<FsFileWriteRange>
        + Yields<FsFileTruncate>
        + Yields<FsFileRemove>
        + Yields<FsFileCopy>
        + Yields<FsFileSync>
        + Yields<FsDirRead>
        + Yields<FsDirCreate>
        + Yields<FsDirRemove>
        + Yields<FsDirSync>
        + Yields<FsPathRename>
        + Yields<FsPathMeta>
        + Yields<FsPathCanonicalize>
{
}

vocab! {
    Fs, FsYield, FsOutput {
        FileRead(FsFileRead),
        FileWrite(FsFileWrite),
        FileReadRange(FsFileReadRange),
        FileWriteRange(FsFileWriteRange),
        FileTruncate(FsFileTruncate),
        FileRemove(FsFileRemove),
        FileCopy(FsFileCopy),
        FileSync(FsFileSync),
        DirRead(FsDirRead),
        DirCreate(FsDirCreate),
        DirRemove(FsDirRemove),
        DirSync(FsDirSync),
        PathRename(FsPathRename),
        PathMeta(FsPathMeta),
        PathCanonicalize(FsPathCanonicalize),
    }
}

/// The [`Fs`] group of requests, for a vocabulary entry: every file,
/// directory and path request.
///
/// Embedded by an entry written `Fs(group io_fs::fs_group)`.
#[macro_export]
macro_rules! fs_group {
    (@yield) => { $crate::FsYield };
    (@output $a:lifetime) => { $crate::FsOutput<$a> };
    (@embed $io:tt, $($args:tt)*) => {
        $io::vocab!(@embed $crate::Fs, [
            $crate::file::FsFileRead,
            $crate::file::FsFileWrite,
            $crate::file::FsFileReadRange,
            $crate::file::FsFileWriteRange,
            $crate::file::FsFileTruncate,
            $crate::file::FsFileRemove,
            $crate::file::FsFileCopy,
            $crate::file::FsFileSync,
            $crate::dir::FsDirRead,
            $crate::dir::FsDirCreate,
            $crate::dir::FsDirRemove,
            $crate::dir::FsDirSync,
            $crate::path::FsPathRename,
            $crate::path::FsPathMeta,
            $crate::path::FsPathCanonicalize,
        ], $($args)*);
    };
}

/// Every filesystem request fails with an [`FsError`], goes to [`FsSlot`]
/// and forwards with its reply going up as is: each reply owns its data.
macro_rules! fs_request {
    ($($q:ty),* $(,)?) => {
        $(
            impl Fallible for $q {
                type Error = FsError;

                fn fail<'a>(err: FsError) -> Self::Output<'a> {
                    Err(err)
                }
            }

            impl Route for $q {
                type Slot = FsSlot;
            }

            impl Forward for $q {
                fn forward<V, W, B>(
                    io: Io<V>,
                    ask: Self::Params,
                    answer: Answer<'_, W, B>,
                ) -> impl Future<Output = ()>
                where
                    V: Yields<Self>,
                    W: Yields<Self>,
                    B: HostBuffers,
                {
                    owned::<Self, _, _, _, _>(io, ask, answer)
                }
            }
        )*
    };
}

fs_request!(
    FsFileRead,
    FsFileWrite,
    FsFileReadRange,
    FsFileWriteRange,
    FsFileTruncate,
    FsFileRemove,
    FsFileCopy,
    FsFileSync,
    FsDirRead,
    FsDirCreate,
    FsDirRemove,
    FsDirSync,
    FsPathRename,
    FsPathMeta,
    FsPathCanonicalize,
);

/// The filesystem requests, asked through the [`Io`] token, each reply as
/// is.
///
/// Implemented for every `Io`: bring it in scope (`use io_fs::FsAsk`) and
/// ask `io.file_read(...)`, `io.dir_read(...)` and the others; each holds
/// when the vocabulary yields its request.
pub trait FsAsk: Copy {
    /// The vocabulary the token asks over.
    type Vocab: Vocab;

    /// Reads the whole file at `path`.
    fn file_read(self, path: impl Into<FsPath>) -> FsYielding<Self::Vocab, FsFileRead, Vec<u8>>
    where
        Self::Vocab: Yields<FsFileRead>;

    /// Writes a whole file, as `params` say.
    fn file_write(self, params: FsFileWriteParams) -> FsYielding<Self::Vocab, FsFileWrite, ()>
    where
        Self::Vocab: Yields<FsFileWrite>;

    /// Reads at most `len` bytes of the file at `path` from `offset`.
    fn file_read_range(
        self,
        path: impl Into<String>,
        offset: u64,
        len: usize,
    ) -> FsYielding<Self::Vocab, FsFileReadRange, Vec<u8>>
    where
        Self::Vocab: Yields<FsFileReadRange>;

    /// Writes `bytes` into the existing file at `path` from `offset`.
    fn file_write_range(
        self,
        path: impl Into<String>,
        offset: u64,
        bytes: Vec<u8>,
    ) -> FsYielding<Self::Vocab, FsFileWriteRange, ()>
    where
        Self::Vocab: Yields<FsFileWriteRange>;

    /// Cuts or extends the existing file at `path` to `len` bytes.
    fn file_truncate(
        self,
        path: impl Into<String>,
        len: u64,
    ) -> FsYielding<Self::Vocab, FsFileTruncate, ()>
    where
        Self::Vocab: Yields<FsFileTruncate>;

    /// Removes the file at `path`.
    fn file_remove(self, path: impl Into<String>) -> FsYielding<Self::Vocab, FsFileRemove, ()>
    where
        Self::Vocab: Yields<FsFileRemove>;

    /// Copies the file at `from` to `to`.
    fn file_copy(
        self,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> FsYielding<Self::Vocab, FsFileCopy, u64>
    where
        Self::Vocab: Yields<FsFileCopy>;

    /// Flushes the file at `path` to stable storage.
    fn file_sync(self, path: impl Into<String>) -> FsYielding<Self::Vocab, FsFileSync, ()>
    where
        Self::Vocab: Yields<FsFileSync>;

    /// Lists the directory at `path`.
    fn dir_read(
        self,
        path: impl Into<String>,
    ) -> FsYielding<Self::Vocab, FsDirRead, Vec<FsDirEntry>>
    where
        Self::Vocab: Yields<FsDirRead>;

    /// Creates the directory at `path` and its missing parents.
    fn dir_create(self, path: impl Into<String>) -> FsYielding<Self::Vocab, FsDirCreate, ()>
    where
        Self::Vocab: Yields<FsDirCreate>;

    /// Removes the directory at `path`, with everything inside when
    /// `recursive`.
    fn dir_remove(
        self,
        path: impl Into<String>,
        recursive: bool,
    ) -> FsYielding<Self::Vocab, FsDirRemove, ()>
    where
        Self::Vocab: Yields<FsDirRemove>;

    /// Flushes the directory at `path` to stable storage.
    fn dir_sync(self, path: impl Into<String>) -> FsYielding<Self::Vocab, FsDirSync, ()>
    where
        Self::Vocab: Yields<FsDirSync>;

    /// Renames `from` to `to`.
    fn path_rename(
        self,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> FsYielding<Self::Vocab, FsPathRename, ()>
    where
        Self::Vocab: Yields<FsPathRename>;

    /// Reads the metadata of `path`.
    fn path_meta(self, path: impl Into<FsPath>) -> FsYielding<Self::Vocab, FsPathMeta, FsMeta>
    where
        Self::Vocab: Yields<FsPathMeta>;

    /// Resolves `path` to its absolute form.
    fn path_canonicalize(
        self,
        path: impl Into<String>,
    ) -> FsYielding<Self::Vocab, FsPathCanonicalize, String>
    where
        Self::Vocab: Yields<FsPathCanonicalize>;
}

impl<V: Vocab> FsAsk for Io<V> {
    type Vocab = V;

    fn file_read(self, path: impl Into<FsPath>) -> FsYielding<V, FsFileRead, Vec<u8>>
    where
        V: Yields<FsFileRead>,
    {
        Yielding::new(path.into(), |reply| reply)
    }

    fn file_write(self, params: FsFileWriteParams) -> FsYielding<V, FsFileWrite, ()>
    where
        V: Yields<FsFileWrite>,
    {
        Yielding::new(params, |reply| reply)
    }

    fn file_read_range(
        self,
        path: impl Into<String>,
        offset: u64,
        len: usize,
    ) -> FsYielding<V, FsFileReadRange, Vec<u8>>
    where
        V: Yields<FsFileReadRange>,
    {
        let path = path.into();
        Yielding::new(FsFileReadRangeParams { path, offset, len }, |reply| reply)
    }

    fn file_write_range(
        self,
        path: impl Into<String>,
        offset: u64,
        bytes: Vec<u8>,
    ) -> FsYielding<V, FsFileWriteRange, ()>
    where
        V: Yields<FsFileWriteRange>,
    {
        let path = path.into();
        let params = FsFileWriteRangeParams {
            path,
            offset,
            bytes,
        };
        Yielding::new(params, |reply| reply)
    }

    fn file_truncate(self, path: impl Into<String>, len: u64) -> FsYielding<V, FsFileTruncate, ()>
    where
        V: Yields<FsFileTruncate>,
    {
        let path = path.into();
        Yielding::new(FsFileTruncateParams { path, len }, |reply| reply)
    }

    fn file_remove(self, path: impl Into<String>) -> FsYielding<V, FsFileRemove, ()>
    where
        V: Yields<FsFileRemove>,
    {
        Yielding::new(path.into(), |reply| reply)
    }

    fn file_copy(
        self,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> FsYielding<V, FsFileCopy, u64>
    where
        V: Yields<FsFileCopy>,
    {
        let (from, to) = (from.into(), to.into());
        Yielding::new(FsPathPair { from, to }, |reply| reply)
    }

    fn file_sync(self, path: impl Into<String>) -> FsYielding<V, FsFileSync, ()>
    where
        V: Yields<FsFileSync>,
    {
        Yielding::new(path.into(), |reply| reply)
    }

    fn dir_read(self, path: impl Into<String>) -> FsYielding<V, FsDirRead, Vec<FsDirEntry>>
    where
        V: Yields<FsDirRead>,
    {
        Yielding::new(path.into(), |reply| reply)
    }

    fn dir_create(self, path: impl Into<String>) -> FsYielding<V, FsDirCreate, ()>
    where
        V: Yields<FsDirCreate>,
    {
        Yielding::new(path.into(), |reply| reply)
    }

    fn dir_remove(self, path: impl Into<String>, recursive: bool) -> FsYielding<V, FsDirRemove, ()>
    where
        V: Yields<FsDirRemove>,
    {
        let path = path.into();
        Yielding::new(FsDirRemoveParams { path, recursive }, |reply| reply)
    }

    fn dir_sync(self, path: impl Into<String>) -> FsYielding<V, FsDirSync, ()>
    where
        V: Yields<FsDirSync>,
    {
        Yielding::new(path.into(), |reply| reply)
    }

    fn path_rename(
        self,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> FsYielding<V, FsPathRename, ()>
    where
        V: Yields<FsPathRename>,
    {
        let (from, to) = (from.into(), to.into());
        Yielding::new(FsPathPair { from, to }, |reply| reply)
    }

    fn path_meta(self, path: impl Into<FsPath>) -> FsYielding<V, FsPathMeta, FsMeta>
    where
        V: Yields<FsPathMeta>,
    {
        Yielding::new(path.into(), |reply| reply)
    }

    fn path_canonicalize(self, path: impl Into<String>) -> FsYielding<V, FsPathCanonicalize, String>
    where
        V: Yields<FsPathCanonicalize>,
    {
        Yielding::new(path.into(), |reply| reply)
    }
}
