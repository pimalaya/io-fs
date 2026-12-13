//! # Filesystem group
//!
//! The filesystem group: each request reaches the host with what it asks
//! and its reply the coroutine, failures keep the host's error whole, and
//! the group forwards from any vocabulary embedding it.

use std::{error::Error, future::Future, io, pin::Pin, pin::pin, time::Duration};

use io_free::{
    buffer::ReadBuffer,
    io::Io,
    pump::{Pump, PumpState},
    vocab,
    vocab::{Fallible, Request, Yields},
};
use io_fs::{dir::*, file::*, path::*, *};

/// Reads a frozen clock, a request of this test alone.
pub enum TimeNow {}

impl Request for TimeNow {
    type Params = ();
    type Output<'a> = Duration;
}

vocab! {
    App, AppYield, AppOutput {
        Fs(group io_fs::fs_group),
        Now(TimeNow),
    }
}

vocab! {
    Files, FilesYield, FilesOutput {
        Fs(group io_fs::fs_group),
    }
}

fn meta() -> FsMeta {
    FsMeta {
        kind: FsKind::File,
        len: 5,
        modified: Some(Duration::from_secs(7)),
        inode: 9,
    }
}

fn entry() -> FsDirEntry {
    FsDirEntry {
        name: String::from("cur"),
        kind: FsKind::Dir,
        link: true,
    }
}

/// Asks every request of the group once, through a vocabulary bound by the
/// group's capability only, and gathers the replies.
async fn tour<V: FsIo>(io: Io<V>) -> Vec<String> {
    let write = FsFileWriteParams {
        path: String::from("w"),
        bytes: b"whole".to_vec(),
        mode: FsFileWriteMode::CreateNew,
        private: true,
    };

    vec![
        format!("{:?}", io.file_read("r").await),
        format!("{:?}", io.file_write(write).await),
        format!("{:?}", io.file_read_range("rr", 3, 4).await),
        format!("{:?}", io.file_write_range("wr", 5, b"x".to_vec()).await),
        format!("{:?}", io.file_truncate("t", 6).await),
        format!("{:?}", io.file_remove("fr").await),
        format!("{:?}", io.file_copy("c1", "c2").await),
        format!("{:?}", io.file_sync("fs").await),
        format!("{:?}", io.dir_read("dr").await),
        format!("{:?}", io.dir_create("dc").await),
        format!("{:?}", io.dir_remove("dx", true).await),
        format!("{:?}", io.dir_sync("ds").await),
        format!("{:?}", io.path_rename("m1", "m2").await),
        format!("{:?}", io.path_meta("pm").await),
        format!("{:?}", io.path_canonicalize("pc").await),
    ]
}

/// Answers each request of the group with a reply naming what it asked.
fn reply(ask: FsYield) -> FsOutput<'static> {
    match ask {
        FsYield::FileRead(path) => FsOutput::FileRead(Ok(path.0)),
        FsYield::FileWrite(params) => {
            let expected = FsFileWriteParams {
                path: String::from("w"),
                bytes: b"whole".to_vec(),
                mode: FsFileWriteMode::CreateNew,
                private: true,
            };
            assert_eq!(params, expected);
            FsOutput::FileWrite(Ok(()))
        }
        FsYield::FileReadRange(FsFileReadRangeParams { path, offset, len }) => {
            assert_eq!((path.as_str(), offset, len), ("rr", 3, 4));
            FsOutput::FileReadRange(Ok(b"part".to_vec()))
        }
        FsYield::FileWriteRange(FsFileWriteRangeParams {
            path,
            offset,
            bytes,
        }) => {
            assert_eq!((path.as_str(), offset, bytes), ("wr", 5, b"x".to_vec()));
            FsOutput::FileWriteRange(Ok(()))
        }
        FsYield::FileTruncate(FsFileTruncateParams { path, len }) => {
            assert_eq!((path.as_str(), len), ("t", 6));
            FsOutput::FileTruncate(Ok(()))
        }
        FsYield::FileRemove(path) => {
            assert_eq!(path, "fr");
            FsOutput::FileRemove(FsFileRemove::fail(FsError::NotFound))
        }
        FsYield::FileCopy(FsPathPair { from, to }) => {
            assert_eq!((from.as_str(), to.as_str()), ("c1", "c2"));
            FsOutput::FileCopy(Ok(11))
        }
        FsYield::FileSync(path) => {
            assert_eq!(path, "fs");
            FsOutput::FileSync(Ok(()))
        }
        FsYield::DirRead(path) => {
            assert_eq!(path, "dr");
            FsOutput::DirRead(Ok(vec![entry()]))
        }
        FsYield::DirCreate(path) => {
            assert_eq!(path, "dc");
            FsOutput::DirCreate(FsDirCreate::fail(FsError::AlreadyExists))
        }
        FsYield::DirRemove(FsDirRemoveParams { path, recursive }) => {
            assert_eq!((path.as_str(), recursive), ("dx", true));
            FsOutput::DirRemove(Ok(()))
        }
        FsYield::DirSync(path) => {
            assert_eq!(path, "ds");
            FsOutput::DirSync(FsDirSync::fail(FsError::PermissionDenied))
        }
        FsYield::PathRename(FsPathPair { from, to }) => {
            assert_eq!((from.as_str(), to.as_str()), ("m1", "m2"));
            FsOutput::PathRename(Ok(()))
        }
        FsYield::PathMeta(path) => {
            assert_eq!(path, "pm");
            FsOutput::PathMeta(Ok(meta()))
        }
        FsYield::PathCanonicalize(path) => {
            assert_eq!(path, "pc");
            FsOutput::PathCanonicalize(Ok(String::from("/abs/pc")))
        }
    }
}

/// The replies [`tour`] gathers from [`reply`].
fn expected() -> Vec<String> {
    let not_found: Result<(), FsError> = Err(FsError::NotFound);
    let exists: Result<(), FsError> = Err(FsError::AlreadyExists);
    let denied: Result<(), FsError> = Err(FsError::PermissionDenied);
    let ok: Result<(), FsError> = Ok(());

    vec![
        format!("{:?}", Ok::<_, FsError>(b"r".to_vec())),
        format!("{ok:?}"),
        format!("{:?}", Ok::<_, FsError>(b"part".to_vec())),
        format!("{ok:?}"),
        format!("{ok:?}"),
        format!("{not_found:?}"),
        format!("{:?}", Ok::<u64, FsError>(11)),
        format!("{ok:?}"),
        format!("{:?}", Ok::<_, FsError>(vec![entry()])),
        format!("{exists:?}"),
        format!("{ok:?}"),
        format!("{denied:?}"),
        format!("{ok:?}"),
        format!("{:?}", Ok::<_, FsError>(meta())),
        format!("{:?}", Ok::<_, FsError>(String::from("/abs/pc"))),
    ]
}

#[test]
fn every_request_reaches_the_host_and_its_reply_the_coroutine() {
    let coroutine = pin!(tour(Io::<App>::new()));
    let mut pump = Pump::<App, _, _>::new(coroutine, ReadBuffer::new(4, 64));
    let mut asked = 0;

    let output = loop {
        match pump.resume() {
            PumpState::Yielded {
                request: AppYield::Fs(ask),
                answer,
            } => {
                asked += 1;
                answer.reply(AppOutput::Fs(reply(ask)));
            }
            PumpState::Yielded { .. } => panic!("unexpected request"),
            PumpState::Complete(output) => break output,
        }
    };

    assert_eq!(asked, 15);
    assert_eq!(output, expected());
}

#[test]
fn a_failure_keeps_the_host_error_whole() {
    let coroutine = async {
        let io = Io::<App>::new();
        io.file_read("gone").await
    };

    let coroutine = pin!(coroutine);
    let mut pump = Pump::<App, _, _>::new(coroutine, ReadBuffer::new(4, 64));

    let output = loop {
        match pump.resume() {
            PumpState::Yielded {
                request: AppYield::Fs(FsYield::FileRead(_)),
                answer,
            } => {
                let err = io::Error::new(io::ErrorKind::StorageFull, "disk full");
                let reply = FsFileRead::fail(FsError::failed(err));
                answer.reply(<App as Yields<FsFileRead>>::reply(reply));
            }
            PumpState::Yielded { .. } => panic!("unexpected request"),
            PumpState::Complete(output) => break output,
        }
    };

    let err = output.unwrap_err();
    assert!(matches!(err, FsError::Failed(_)));
    assert_eq!(err.to_string(), "Filesystem request failed");

    let source = err.source().unwrap().downcast_ref::<io::Error>().unwrap();
    assert_eq!(source.kind(), io::ErrorKind::StorageFull);
    assert_eq!(source.to_string(), "disk full");
}

#[test]
fn an_error_of_the_group_says_what_failed() {
    let cases = [
        (FsError::NotFound, "Path not found"),
        (FsError::AlreadyExists, "Path already exists"),
        (FsError::PermissionDenied, "Permission denied on path"),
        (
            FsError::Replaced,
            "Path no longer leads to the file held at it",
        ),
        (
            FsError::Interrupted,
            "Filesystem request interrupted by the host",
        ),
    ];

    for (err, message) in cases {
        assert_eq!(err.to_string(), message);
        assert!(err.source().is_none());
    }
}

/// A layer over `App` answering the clock itself (a frozen one) and passing
/// the filesystem group down with the group's own `forward`, `inner` pinned
/// by the caller.
async fn frozen<F: Future>(inner: Pin<&mut F>) -> F::Output {
    let mut pump = Pump::<App, _, _>::new(inner, ReadBuffer::new(4, 64));

    loop {
        match pump.resume() {
            PumpState::Yielded {
                request: ask,
                answer,
            } => match ask {
                AppYield::Fs(ask) => ask.forward(Io::<Files>::new(), answer).await,
                AppYield::Now(()) => answer.reply(AppOutput::Now(Duration::from_secs(42))),
            },
            PumpState::Complete(output) => break output,
        }
    }
}

#[test]
fn the_group_forwards_from_a_vocabulary_embedding_it() {
    let inner = async {
        let io = Io::<App>::new();
        let replies = tour(io).await;
        (replies, io.r#yield::<TimeNow, _, _>((), |now| now).await)
    };

    let inner = pin!(inner);
    let coroutine = pin!(frozen(inner));
    let mut pump = Pump::<Files, _, _>::new(coroutine, ReadBuffer::new(4, 64));
    let mut asked = 0;

    let output = loop {
        match pump.resume() {
            PumpState::Yielded {
                request: FilesYield::Fs(ask),
                answer,
            } => {
                asked += 1;
                answer.reply(FilesOutput::Fs(reply(ask)));
            }
            PumpState::Complete(output) => break output,
        }
    };

    assert_eq!(asked, 15);
    assert_eq!(output, (expected(), Duration::from_secs(42)));
}

/// A path replaced behind the host is told from any other failure by its
/// variant alone, through a layer too: the host's own error type is not
/// needed.
#[test]
fn a_replaced_path_reaches_the_coroutine_as_such() {
    let inner = async {
        let io = Io::<App>::new();
        let written = io.file_write_range("mbox", 5, b"x".to_vec()).await;
        let synced = io.file_sync("mbox").await;
        (written, synced)
    };

    let inner = pin!(inner);
    let coroutine = pin!(frozen(inner));
    let mut pump = Pump::<Files, _, _>::new(coroutine, ReadBuffer::new(4, 64));

    let (written, synced) = loop {
        match pump.resume() {
            PumpState::Yielded {
                request: FilesYield::Fs(FsYield::FileWriteRange(_)),
                answer,
            } => {
                let reply = FsFileWriteRange::fail(FsError::Replaced);
                answer.reply(FilesOutput::Fs(FsOutput::FileWriteRange(reply)));
            }
            PumpState::Yielded {
                request: FilesYield::Fs(FsYield::FileSync(_)),
                answer,
            } => {
                let err = io::Error::new(io::ErrorKind::StaleNetworkFileHandle, "stale");
                let reply = FsFileSync::fail(FsError::failed(err));
                answer.reply(FilesOutput::Fs(FsOutput::FileSync(reply)));
            }
            PumpState::Yielded { .. } => panic!("unexpected request"),
            PumpState::Complete(output) => break output,
        }
    };

    let replaced = written.unwrap_err();
    assert!(matches!(replaced, FsError::Replaced));
    assert_eq!(
        replaced.to_string(),
        "Path no longer leads to the file held at it"
    );
    assert!(replaced.source().is_none());
    assert!(matches!(synced, Err(FsError::Failed(_))));
}

/// A path that is not UTF-8 reaches the host byte for byte, and shows
/// with U+FFFD in place of each invalid sequence.
#[test]
fn a_path_not_utf8_reaches_the_host_exactly() {
    let raw = b"conf\xffig.toml".to_vec();
    let path = FsPath(raw.clone());

    assert_eq!(path.to_str(), None);
    assert_eq!(path.to_string(), "conf\u{FFFD}ig.toml");
    assert_eq!(FsPath::from("a/b"), "a/b");
    assert_eq!(FsPath::from(String::from("a/b")).to_str(), Some("a/b"));

    let read = |io: Io<Files>| async move {
        let meta = io.path_meta(path.clone()).await.map(|meta| meta.len);
        let bytes = io.file_read(path).await;
        (meta, bytes)
    };

    let coroutine = pin!(read(Io::new()));
    let mut pump = Pump::<Files, _, _>::new(coroutine, ReadBuffer::new(4, 64));
    let mut seen = Vec::new();

    let (meta, bytes) = loop {
        match pump.resume() {
            PumpState::Yielded {
                request: FilesYield::Fs(FsYield::PathMeta(path)),
                answer,
            } => {
                seen.push(path.0);
                answer.reply(FilesOutput::Fs(FsOutput::PathMeta(Ok(meta()))));
            }
            PumpState::Yielded {
                request: FilesYield::Fs(FsYield::FileRead(path)),
                answer,
            } => {
                seen.push(path.0);
                answer.reply(FilesOutput::Fs(FsOutput::FileRead(Ok(b"x".to_vec()))));
            }
            PumpState::Yielded { .. } => panic!("unexpected request"),
            PumpState::Complete(output) => break output,
        }
    };

    assert_eq!(meta.unwrap(), 5);
    assert_eq!(bytes.unwrap(), b"x");
    assert_eq!(seen, [raw.clone(), raw]);
}

/// A host fails any request of the group through `Answer::fail`, from a
/// vocabulary embedding the group.
#[test]
fn a_host_failing_through_the_answer_reaches_the_coroutine() {
    let coroutine = async {
        let io = Io::<App>::new();
        io.dir_read("missing").await
    };

    let coroutine = pin!(coroutine);
    let mut pump = Pump::<App, _, _>::new(coroutine, ReadBuffer::new(4, 64));

    let output = loop {
        match pump.resume() {
            PumpState::Yielded {
                request: AppYield::Fs(FsYield::DirRead(path)),
                answer,
            } => {
                assert_eq!(path, "missing");
                answer.fail::<FsDirRead>(FsError::NotFound);
            }
            PumpState::Yielded { .. } => panic!("unexpected request"),
            PumpState::Complete(output) => break output,
        }
    };

    assert!(matches!(output, Err(FsError::NotFound)));
}
