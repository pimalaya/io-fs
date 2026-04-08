#![cfg(feature = "tokio")]

use std::{collections::BTreeMap, path::Path};

use io_fs::{
    coroutines::{
        copy::{FsCopy, FsCopyResult},
        dir_create::{FsDirCreate, FsDirCreateResult},
        dir_read::{FsDirRead, FsDirReadResult},
        dir_remove::{FsDirRemove, FsDirRemoveResult},
        file_create::{FsFileCreate, FsFileCreateResult},
        file_read::{FsFileRead, FsFileReadResult},
        file_remove::{FsFileRemove, FsFileRemoveResult},
        rename::{FsRename, FsRenameResult},
    },
    runtimes::tokio::handle,
};
use tempfile::tempdir;

/// Builds a path string from a base directory and path segments.
fn p(base: &Path, segs: &[&str]) -> String {
    let mut out = base.display().to_string();
    for seg in segs {
        out.push('/');
        out.push_str(seg);
    }
    out
}

#[tokio::test]
async fn tokio() {
    let _ = env_logger::try_init();

    let workdir = tempdir().unwrap();
    let root = workdir.path();

    // create directories

    let mut arg = None;
    let mut coroutine =
        FsDirCreate::new([p(root, &["dir1"]), p(root, &["dir2"]), p(root, &["dir3"])]);

    loop {
        match coroutine.resume(arg.take()) {
            FsDirCreateResult::Ok => break,
            FsDirCreateResult::Err(err) => panic!("{err}"),
            FsDirCreateResult::Io(input) => arg = Some(handle(input).await.unwrap()),
        }
    }

    assert!(root.join("dir1").is_dir());
    assert!(root.join("dir2").is_dir());
    assert!(root.join("dir3").is_dir());

    // create files

    let mut arg = None;
    let mut coroutine = FsFileCreate::new([
        (p(root, &["dir1", "file1"]), *b"file1"),
        (p(root, &["dir2", "file2"]), *b"file2"),
        (p(root, &["dir2", "file3"]), *b"file3"),
    ]);

    loop {
        match coroutine.resume(arg.take()) {
            FsFileCreateResult::Ok => break,
            FsFileCreateResult::Err(err) => panic!("{err}"),
            FsFileCreateResult::Io(input) => arg = Some(handle(input).await.unwrap()),
        }
    }

    assert!(root.join("dir1").join("file1").is_file());
    assert!(root.join("dir2").join("file2").is_file());
    assert!(root.join("dir2").join("file3").is_file());

    // copy a file

    let mut arg = None;
    let mut coroutine = FsCopy::new([(p(root, &["dir1", "file1"]), p(root, &["dir2", "file1"]))]);

    loop {
        match coroutine.resume(arg.take()) {
            FsCopyResult::Ok => break,
            FsCopyResult::Err(err) => panic!("{err}"),
            FsCopyResult::Io(input) => arg = Some(handle(input).await.unwrap()),
        }
    }

    assert!(root.join("dir1").join("file1").is_file());
    assert!(root.join("dir2").join("file1").is_file());

    // read directory

    let mut arg = None;
    let mut coroutine = FsDirRead::new([p(root, &["dir1"])]);

    let entries = loop {
        match coroutine.resume(arg.take()) {
            FsDirReadResult::Ok(entries) => break entries,
            FsDirReadResult::Err(err) => panic!("{err}"),
            FsDirReadResult::Io(input) => arg = Some(handle(input).await.unwrap()),
        }
    };

    let expected = std::collections::BTreeSet::from_iter([p(root, &["dir1", "file1"])]);
    assert_eq!(entries[&p(root, &["dir1"])], expected);

    let mut arg = None;
    let mut coroutine = FsDirRead::new([p(root, &["dir2"])]);

    let entries = loop {
        match coroutine.resume(arg.take()) {
            FsDirReadResult::Ok(entries) => break entries,
            FsDirReadResult::Err(err) => panic!("{err}"),
            FsDirReadResult::Io(input) => arg = Some(handle(input).await.unwrap()),
        }
    };

    let expected = std::collections::BTreeSet::from_iter([
        p(root, &["dir2", "file1"]),
        p(root, &["dir2", "file2"]),
        p(root, &["dir2", "file3"]),
    ]);
    assert_eq!(entries[&p(root, &["dir2"])], expected);

    let mut arg = None;
    let mut coroutine = FsDirRead::new([p(root, &["dir3"])]);

    let entries = loop {
        match coroutine.resume(arg.take()) {
            FsDirReadResult::Ok(entries) => break entries,
            FsDirReadResult::Err(err) => panic!("{err}"),
            FsDirReadResult::Io(input) => arg = Some(handle(input).await.unwrap()),
        }
    };

    assert!(entries[&p(root, &["dir3"])].is_empty());

    // read files

    let mut arg = None;
    let mut coroutine = FsFileRead::new([
        p(root, &["dir1", "file1"]),
        p(root, &["dir2", "file2"]),
        p(root, &["dir2", "file3"]),
    ]);

    let contents = loop {
        match coroutine.resume(arg.take()) {
            FsFileReadResult::Ok(contents) => break contents,
            FsFileReadResult::Err(err) => panic!("{err}"),
            FsFileReadResult::Io(input) => arg = Some(handle(input).await.unwrap()),
        }
    };

    let expected = BTreeMap::from_iter([
        (p(root, &["dir1", "file1"]), b"file1".to_vec()),
        (p(root, &["dir2", "file2"]), b"file2".to_vec()),
        (p(root, &["dir2", "file3"]), b"file3".to_vec()),
    ]);
    assert_eq!(contents, expected);

    // rename

    let mut arg = None;
    let mut coroutine = FsRename::new([(p(root, &["dir2", "file3"]), p(root, &["dir3", "file3"]))]);

    loop {
        match coroutine.resume(arg.take()) {
            FsRenameResult::Ok => break,
            FsRenameResult::Err(err) => panic!("{err}"),
            FsRenameResult::Io(input) => arg = Some(handle(input).await.unwrap()),
        }
    }

    assert!(!root.join("dir2").join("file3").is_file());
    assert!(root.join("dir3").join("file3").is_file());

    // remove files

    let mut arg = None;
    let mut coroutine = FsFileRemove::new([
        p(root, &["dir1", "file1"]),
        p(root, &["dir2", "file1"]),
        p(root, &["dir2", "file2"]),
        p(root, &["dir3", "file3"]),
    ]);

    loop {
        match coroutine.resume(arg.take()) {
            FsFileRemoveResult::Ok => break,
            FsFileRemoveResult::Err(err) => panic!("{err}"),
            FsFileRemoveResult::Io(input) => arg = Some(handle(input).await.unwrap()),
        }
    }

    assert!(!root.join("dir1").join("file1").is_file());
    assert!(!root.join("dir2").join("file1").is_file());
    assert!(!root.join("dir2").join("file2").is_file());
    assert!(!root.join("dir3").join("file3").is_file());

    // remove directories

    let mut arg = None;
    let mut coroutine =
        FsDirRemove::new([p(root, &["dir1"]), p(root, &["dir2"]), p(root, &["dir3"])]);

    loop {
        match coroutine.resume(arg.take()) {
            FsDirRemoveResult::Ok => break,
            FsDirRemoveResult::Err(err) => panic!("{err}"),
            FsDirRemoveResult::Io(input) => arg = Some(handle(input).await.unwrap()),
        }
    }

    assert!(!root.join("dir1").is_dir());
    assert!(!root.join("dir2").is_dir());
    assert!(!root.join("dir3").is_dir());
}
