//! Synchronous filesystem runtime backed by [`std::fs`].

use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{Result, Write},
    path::PathBuf,
};

use log::debug;

use crate::io::{FsInput, FsOutput};

/// Processes a [`FsInput`] request synchronously using [`std::fs`].
pub fn handle(input: FsInput) -> Result<FsOutput> {
    match input {
        FsInput::Copy { pairs } => copy(pairs),
        FsInput::DirCreate { paths } => dir_create(paths),
        FsInput::DirRead { paths } => dir_read(paths),
        FsInput::DirRemove { paths } => dir_remove(paths),
        FsInput::FileCreate { files } => file_create(files),
        FsInput::FileRead { paths } => file_read(paths),
        FsInput::FileRemove { paths } => file_remove(paths),
        FsInput::Rename { pairs } => rename(pairs),
    }
}

/// Copies each `(source, target)` pair.
pub fn copy(pairs: Vec<(String, String)>) -> Result<FsOutput> {
    for (source, target) in pairs {
        fs::copy(PathBuf::from(source), PathBuf::from(target))?;
    }

    Ok(FsOutput::Copy)
}

/// Creates each directory in `paths`.
pub fn dir_create(paths: BTreeSet<String>) -> Result<FsOutput> {
    for path in paths {
        fs::create_dir(PathBuf::from(path))?;
    }

    Ok(FsOutput::DirCreate)
}

/// Reads all entries inside each of the given directory `paths`.
pub fn dir_read(paths: BTreeSet<String>) -> Result<FsOutput> {
    let mut entries = BTreeMap::new();

    for path in paths {
        let mut children = BTreeSet::new();

        for entry in fs::read_dir(PathBuf::from(&path))? {
            match entry {
                Ok(entry) => {
                    children.insert(entry.path().to_string_lossy().into_owned());
                }
                Err(err) => {
                    debug!("ignore invalid directory entry: {err}");
                }
            }
        }

        entries.insert(path, children);
    }

    Ok(FsOutput::DirRead { entries })
}

/// Removes each directory in `paths` and all their contents.
pub fn dir_remove(paths: BTreeSet<String>) -> Result<FsOutput> {
    for path in paths {
        fs::remove_dir_all(PathBuf::from(path))?;
    }

    Ok(FsOutput::DirRemove)
}

/// Creates each file in `files` with its associated contents.
pub fn file_create(files: BTreeMap<String, Vec<u8>>) -> Result<FsOutput> {
    for (path, contents) in files {
        let mut file = File::create(PathBuf::from(path))?;
        file.write_all(&contents)?;
    }

    Ok(FsOutput::FileCreate)
}

/// Reads the raw contents of each file in `paths`.
pub fn file_read(paths: BTreeSet<String>) -> Result<FsOutput> {
    let mut contents = BTreeMap::new();

    for path in paths {
        let data = fs::read(PathBuf::from(&path))?;
        contents.insert(path, data);
    }

    Ok(FsOutput::FileRead { contents })
}

/// Removes each file in `paths`.
pub fn file_remove(paths: BTreeSet<String>) -> Result<FsOutput> {
    for path in paths {
        fs::remove_file(PathBuf::from(path))?;
    }

    Ok(FsOutput::FileRemove)
}

/// Renames or moves each `(from, to)` pair.
pub fn rename(pairs: Vec<(String, String)>) -> Result<FsOutput> {
    for (from, to) in pairs {
        fs::rename(PathBuf::from(from), PathBuf::from(to))?;
    }

    Ok(FsOutput::Rename)
}
