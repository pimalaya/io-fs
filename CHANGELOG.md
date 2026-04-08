# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Added `FsInput` and `FsOutput` to replace the unified `FsIo` enum.
  `FsInput` is emitted by coroutines; `FsOutput` is returned by runtimes.

- Added copy coroutine `FsCopy`.

- Added `no_std + alloc` support for the coroutine layer. The `std`
  feature gate enables the std runtime; the `tokio` feature gate
  enables the async runtime and implies `std`.

### Changed

- Replaced `std::path::PathBuf` with `alloc::string::String` for all
  path representations in `FsInput`, `FsOutput`, and coroutines.
  Runtimes convert to `PathBuf` internally.

- Replaced `HashMap`/`HashSet` with `BTreeMap`/`BTreeSet` from
  `alloc::collections` throughout `FsInput`, `FsOutput`, and
  coroutines.

- Each coroutine now accepts a collection (one or more items) rather
  than a single item, while keeping singular naming:
  `FsDirCreate`, `FsDirRemove`, `FsFileCreate`, `FsFileRead`,
  `FsFileRemove`.

- Removed `Metadata` struct (was only returned by `FsFileCreate`).

- Renamed all coroutines to follow the `Fs<Type><Verb>` convention
  and renamed source files from hyphenated to snake\_case.

- Renamed `FsError::InvalidArgument` to `FsError::UnexpectedOutput`
  to align with the `FsInput`/`FsOutput` split.

- `tokio` feature now implies `std`.

- Bumped MSRV to `1.87`.

- Bumped edition to `2024`.

- Changed default features from `["std", "tokio"]` to `[]`.

## [0.0.1] - 2025-07-30

### Added

- Initiated io, coroutines and runtimes.
- Added std and tokio tests.
- Added dual license MIT and Apache 2.0.
- Added audit workflow.

### Changed

- Made use of `thiserror`, simplify imports.
- Made use of common `FsError` and `FsResult`.

[unreleased]: https://github.com/pimalaya/io-fs/compare/v0.0.1...HEAD
[0.0.1]: https://github.com/pimalaya/io-fs/compare/root..v0.0.1
