# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Added the filesystem requests, carved out of io-free's `fs` module: files (`FsFileRead`, `FsFileWrite`, `FsFileReadRange`, `FsFileWriteRange`, `FsFileTruncate`, `FsFileRemove`, `FsFileCopy`, `FsFileSync`), directories (`FsDirRead`, `FsDirCreate`, `FsDirRemove`, `FsDirSync`) and paths (`FsPathRename`, `FsPathMeta`, `FsPathCanonicalize`), failing with `FsError`, with the `Fs` group, its `fs_group!` macro, the `FsIo` capability and the `FsSlot` slot.

  Paths `io_free::fs::*` become `io_fs::*` (`io_fs::file`, `io_fs::dir` and `io_fs::path` staying modules), `group io_free::fs_group` becomes `group io_fs::fs_group`, and `io_free::slot::Fs` becomes `io_fs::FsSlot`. The `Io` methods come with the `FsAsk` trait, `FsYielding` names their futures, and `FsFallible` gives way to io-free's `Fallible` (`type Error = FsError`), so a host also fails a request with `Answer::fail`.

### Removed

- Removed the 0.0.x model entirely (the copy, create, read, remove and rename coroutines, the std, tokio and rayon runtimes): 0.1.0 is a new crate under the same name, the filesystem requests of io-free coroutines.

## [0.0.1] - 2025-07-30

### Added

- Initiated io, coroutines and runtimes.
- Added std and tokio tests.
- Added dual license MIT and Apache 2.0.
- Added audit workflow.

### Changed

- Made use of `thiserror`, simplify imports.
- Made use of common `FsError` and `FsResult`.

[0.0.1]: https://github.com/pimalaya/io-fs/compare/root..v0.0.1
[unreleased]: https://github.com/pimalaya/io-fs/compare/v0.0.1...HEAD
