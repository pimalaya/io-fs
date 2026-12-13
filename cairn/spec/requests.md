---
cairn: spec
capability: requests
status: current
---

# Filesystem requests

The filesystem requests of io-fs, how a coroutine asks them, how they fail and how they pass through a layer. A host performs them (io-fs-std), a layer may answer them as a coroutine; io-free knows none of them.

### Requirement: Requests live in the module of their target

Each request SHALL live in the module of its target, `file`, `dir` or `path`, its parameters and replies beside it; `FsError`, the `Fs` group with its `fs_group!` macro, the `FsIo` capability, `FsSlot` and `FsAsk` SHALL live at the crate root. A coroutine SHALL ask them through `FsAsk`, implemented for every `io_free::io::Io`, bound by `FsIo` or by `io_free::vocab::Yields` of the requests it asks. Every request SHALL route to `FsSlot`, so one module serves the filesystem. No module SHALL re-export another's items.

#### Scenario: A file read imported
- GIVEN a coroutine reading a file
- WHEN it imports the request
- THEN it names `io_fs::file::FsFileRead`, and `file_read` comes with `io_fs::FsAsk` in scope

### Requirement: A request names what it asks

A request asking more than one value SHALL ask a struct named after it with the `Params` suffix, one public field per value, never a tuple (`FsPathPair` names the two paths of a rename and a copy). A host SHALL read the fields by name.

#### Scenario: A range read answered
- GIVEN a host answering `FsYield::FileReadRange(params)`
- WHEN it reads the file
- THEN it names the file `params.path`, the start `params.offset` and the most bytes `params.len`

### Requirement: Filesystem requests name one path each

io-fs SHALL offer one request per filesystem operation, each naming one path (two for a rename or a copy), never a set of paths: whole files read and written, ranges read and written at an offset, files truncated, removed, copied and synced, directories read, created with their parents, removed (empty or recursively) and synced, paths renamed, their metadata read and canonicalized.

A path SHALL be a `String` whose components are separated by `/`, which a host passes to its filesystem as is, except for `FsFileRead` and `FsPathMeta`, the two requests a path given by the user reaches (a configuration file named on the command line), whose path SHALL be an `FsPath`: the bytes of the platform's spelling (`OsStr::as_encoded_bytes`, bytes on Unix, WTF-8 on Windows), a text path converting into one as is (`From<String>`, `From<&str>`), shown lossily, a path that is not UTF-8 reaching its file exactly.

A directory's entries SHALL carry their names only, a name that is not valid UTF-8 converted lossily (a request naming that lossy name reaches the file which has it, if any, never the entry listed), their kind with symbolic links followed, and whether the entry is itself a link: a symbolic link leading nowhere SHALL be `Missing` with `link` set, and an entry renamed or removed between the listing and the reading of its kind SHALL be `Missing` with `link` unset, a link included.

The group SHALL embed in a vocabulary as `Fs(group io_fs::fs_group)`. Locks, the clock, randomness and the identity of the process SHALL NOT be filesystem requests.

#### Scenario: A batch of paths
- GIVEN a coroutine needing the content of three files
- WHEN it reads them
- THEN it asks three `FsFileRead`, each answered on its own

#### Scenario: A path that is not UTF-8
- GIVEN an `FsPath` holding the byte `0xFF`
- WHEN a coroutine asks `FsPathMeta` then `FsFileRead` of it
- THEN the host receives the same bytes in both, and the path shows with U+FFFD in place of the byte

### Requirement: Filesystem requests fail without ending the coroutine

Every filesystem reply SHALL be a `Result` over `FsError`: `NotFound` for a missing path or parent, a file standing where a directory is expected counting as missing (a directory renamed over a file is no missing path: it fails with `Failed`), `AlreadyExists` for a path taken, `PermissionDenied`, `Replaced` when the path no longer leads to the file the host holds open at it, `Interrupted` when the host wants the coroutine to stop, and `Failed` keeping the host's error whole as its source.

A missing path SHALL fail with `NotFound`, never be answered as an empty directory or a missing flag. A host holding a file open across requests (for a lock taken on it) SHALL answer `Replaced` to a request on the path it was held at once that path leads elsewhere or nowhere, the request having read and written nothing. Every request SHALL implement `io_free::vocab::Fallible` with `FsError`, which builds the failed reply of any request of the group, and through which a host fails one with `Answer::fail`.

#### Scenario: A file read failing
- GIVEN a coroutine reading a file
- WHEN the host answers it with its own I/O error
- THEN the coroutine gets `FsError::Failed`, whose source downcasts to the host's error

#### Scenario: A directory missing
- GIVEN a coroutine listing a directory that does not exist
- WHEN the host answers
- THEN the coroutine gets `FsError::NotFound`, and lists nothing if that is what a missing directory means to it

#### Scenario: A file as a parent
- GIVEN a file `f`
- WHEN a coroutine reads the metadata of `f/cur`
- THEN it gets `FsError::NotFound`

#### Scenario: A locked file replaced
- GIVEN a host holding a file open at a path, and another program renaming a new file over that path
- WHEN a coroutine writes a range at that path
- THEN the host answers `FsError::Replaced` and writes nothing, and the coroutine stops its update, on a host without std too

### Requirement: The error enum may grow

`FsError` SHALL be `#[non_exhaustive]`: a variant MAY be added in a minor release, and a consumer matching it SHALL keep a wildcard arm.

#### Scenario: A variant added
- GIVEN a consumer matching `FsError` with a wildcard arm
- WHEN a release adds a variant
- THEN the consumer builds unchanged, the new failure taking its wildcard arm

### Requirement: A file is written whole or at a range

`FsFileWrite` SHALL write a file's whole content, creating it or emptying the one there (`Create`), creating it only when none is there in one step (`CreateNew`, failing with `AlreadyExists`), or emptying an existing one only (`Truncate`, failing with `NotFound`), and SHALL create it readable and writable by its owner alone when asked `private`, where the platform has such permissions.

`FsFileReadRange` SHALL read at most the asked length from an offset, fewer bytes meaning the end of the file. `FsFileWriteRange` SHALL write into an existing file at an offset, extending it past its end, and a write starting at or past the end that fails SHALL leave the file at its former length. `FsFileCopy` onto the file itself, both paths leading to one file however spelled, SHALL be refused with `Failed`, the file left whole.

#### Scenario: A temporary file
- GIVEN a coroutine needing a private file of its own beside another
- WHEN it writes a name of its choosing with `CreateNew` and `private`
- THEN the file is created for its owner alone, or the request fails with `AlreadyExists` and the file there is untouched

#### Scenario: An append failing
- GIVEN a file of 100 bytes
- WHEN a write at offset 100 fails midway
- THEN the file is 100 bytes long again

#### Scenario: A file copied onto itself
- GIVEN a file holding `hello`
- WHEN a coroutine copies it to another spelling of its own path
- THEN the host answers `Failed`, and the file still holds `hello`
