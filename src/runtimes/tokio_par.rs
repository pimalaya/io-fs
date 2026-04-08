//! Parallel async filesystem runtime backed by [`tokio::fs`] and
//! [`tokio::task::JoinSet`].

use std::{
    collections::{BTreeMap, BTreeSet},
    io::{Error, Result},
    path::PathBuf,
};

use tokio::{
    fs::{self, File},
    io::AsyncWriteExt,
    task::JoinSet,
};

use crate::io::{FsInput, FsOutput};

/// Processes a [`FsInput`] request in parallel using [`tokio::fs`]
/// and [`tokio::task::JoinSet`].
pub async fn handle(input: FsInput) -> Result<FsOutput> {
    match input {
        FsInput::Copy { pairs } => copy(pairs).await,
        FsInput::DirCreate { paths } => dir_create(paths).await,
        FsInput::DirRead { paths } => dir_read(paths).await,
        FsInput::DirRemove { paths } => dir_remove(paths).await,
        FsInput::FileCreate { files } => file_create(files).await,
        FsInput::FileRead { paths } => file_read(paths).await,
        FsInput::FileRemove { paths } => file_remove(paths).await,
        FsInput::Rename { pairs } => rename(pairs).await,
    }
}

/// Copies each `(source, target)` pair in parallel.
pub async fn copy(pairs: Vec<(String, String)>) -> Result<FsOutput> {
    let mut set = JoinSet::new();

    for (source, target) in pairs {
        set.spawn(fs::copy(PathBuf::from(source), PathBuf::from(target)));
    }

    while let Some(res) = set.join_next().await {
        res.map_err(Error::other)??;
    }

    Ok(FsOutput::Copy)
}

/// Creates each directory in `paths` in parallel.
pub async fn dir_create(paths: BTreeSet<String>) -> Result<FsOutput> {
    let mut set = JoinSet::new();

    for path in paths {
        set.spawn(fs::create_dir(PathBuf::from(path)));
    }

    while let Some(res) = set.join_next().await {
        res.map_err(Error::other)??;
    }

    Ok(FsOutput::DirCreate)
}

/// Reads all entries inside each of the given directory `paths` in
/// parallel.
pub async fn dir_read(paths: BTreeSet<String>) -> Result<FsOutput> {
    let mut set: JoinSet<Result<(String, BTreeSet<String>)>> = JoinSet::new();

    for path in paths {
        set.spawn(async move {
            let mut children = BTreeSet::new();
            let mut dir = fs::read_dir(PathBuf::from(&path)).await?;

            while let Some(entry) = dir.next_entry().await? {
                children.insert(entry.path().to_string_lossy().into_owned());
            }

            Ok((path, children))
        });
    }

    let mut entries = BTreeMap::new();

    while let Some(res) = set.join_next().await {
        let (path, children) = res.map_err(Error::other)??;
        entries.insert(path, children);
    }

    Ok(FsOutput::DirRead { entries })
}

/// Removes each directory in `paths` and all their contents in
/// parallel.
pub async fn dir_remove(paths: BTreeSet<String>) -> Result<FsOutput> {
    let mut set = JoinSet::new();

    for path in paths {
        set.spawn(fs::remove_dir_all(PathBuf::from(path)));
    }

    while let Some(res) = set.join_next().await {
        res.map_err(Error::other)??;
    }

    Ok(FsOutput::DirRemove)
}

/// Creates each file in `files` with its associated contents in
/// parallel.
pub async fn file_create(files: BTreeMap<String, Vec<u8>>) -> Result<FsOutput> {
    let mut set = JoinSet::new();

    for (path, contents) in files {
        set.spawn(async move {
            let mut file = File::create(PathBuf::from(path)).await?;
            file.write_all(&contents).await
        });
    }

    while let Some(res) = set.join_next().await {
        res.map_err(Error::other)??;
    }

    Ok(FsOutput::FileCreate)
}

/// Reads the raw contents of each file in `paths` in parallel.
pub async fn file_read(paths: BTreeSet<String>) -> Result<FsOutput> {
    let mut set: JoinSet<Result<(String, Vec<u8>)>> = JoinSet::new();

    for path in paths {
        set.spawn(async move {
            let data = fs::read(PathBuf::from(&path)).await?;
            Ok((path, data))
        });
    }

    let mut contents = BTreeMap::new();

    while let Some(res) = set.join_next().await {
        let (path, data) = res.map_err(Error::other)??;
        contents.insert(path, data);
    }

    Ok(FsOutput::FileRead { contents })
}

/// Removes each file in `paths` in parallel.
pub async fn file_remove(paths: BTreeSet<String>) -> Result<FsOutput> {
    let mut set = JoinSet::new();

    for path in paths {
        set.spawn(fs::remove_file(PathBuf::from(path)));
    }

    while let Some(res) = set.join_next().await {
        res.map_err(Error::other)??;
    }

    Ok(FsOutput::FileRemove)
}

/// Renames or moves each `(from, to)` pair in parallel.
pub async fn rename(pairs: Vec<(String, String)>) -> Result<FsOutput> {
    let mut set = JoinSet::new();

    for (from, to) in pairs {
        set.spawn(fs::rename(PathBuf::from(from), PathBuf::from(to)));
    }

    while let Some(res) = set.join_next().await {
        res.map_err(Error::other)??;
    }

    Ok(FsOutput::Rename)
}
