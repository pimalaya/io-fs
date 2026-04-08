//! Async filesystem runtime backed by [`tokio::fs`].

use std::{
    collections::{BTreeMap, BTreeSet},
    io::Result,
    path::PathBuf,
};

use tokio::{
    fs::{self, File},
    io::AsyncWriteExt,
};

use crate::io::{FsInput, FsOutput};

/// Processes a [`FsInput`] request asynchronously using
/// [`tokio::fs`].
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

/// Copies each `(source, target)` pair.
pub async fn copy(pairs: Vec<(String, String)>) -> Result<FsOutput> {
    for (source, target) in pairs {
        fs::copy(PathBuf::from(source), PathBuf::from(target)).await?;
    }

    Ok(FsOutput::Copy)
}

/// Creates each directory in `paths`.
pub async fn dir_create(paths: BTreeSet<String>) -> Result<FsOutput> {
    for path in paths {
        fs::create_dir(PathBuf::from(path)).await?;
    }
    Ok(FsOutput::DirCreate)
}

/// Reads all entries inside each of the given directory `paths`.
pub async fn dir_read(paths: BTreeSet<String>) -> Result<FsOutput> {
    let mut entries = BTreeMap::new();

    for path in paths {
        let mut children = BTreeSet::new();
        let mut dir = fs::read_dir(PathBuf::from(&path)).await?;

        while let Some(entry) = dir.next_entry().await? {
            children.insert(entry.path().to_string_lossy().into_owned());
        }

        entries.insert(path, children);
    }

    Ok(FsOutput::DirRead { entries })
}

/// Removes each directory in `paths` and all their contents.
pub async fn dir_remove(paths: BTreeSet<String>) -> Result<FsOutput> {
    for path in paths {
        fs::remove_dir_all(PathBuf::from(path)).await?;
    }

    Ok(FsOutput::DirRemove)
}

/// Creates each file in `files` with its associated contents.
pub async fn file_create(files: BTreeMap<String, Vec<u8>>) -> Result<FsOutput> {
    for (path, contents) in files {
        let mut file = File::create(PathBuf::from(path)).await?;
        file.write_all(&contents).await?;
    }

    Ok(FsOutput::FileCreate)
}

/// Reads the raw contents of each file in `paths`.
pub async fn file_read(paths: BTreeSet<String>) -> Result<FsOutput> {
    let mut contents = BTreeMap::new();

    for path in paths {
        let data = fs::read(PathBuf::from(&path)).await?;
        contents.insert(path, data);
    }

    Ok(FsOutput::FileRead { contents })
}

/// Removes each file in `paths`.
pub async fn file_remove(paths: BTreeSet<String>) -> Result<FsOutput> {
    for path in paths {
        fs::remove_file(PathBuf::from(path)).await?;
    }

    Ok(FsOutput::FileRemove)
}

/// Renames or moves each `(from, to)` pair.
pub async fn rename(pairs: Vec<(String, String)>) -> Result<FsOutput> {
    for (from, to) in pairs {
        fs::rename(PathBuf::from(from), PathBuf::from(to)).await?;
    }

    Ok(FsOutput::Rename)
}
