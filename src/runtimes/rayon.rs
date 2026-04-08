//! Parallel synchronous filesystem runtime backed by [`std::fs`] and
//! [`rayon`].

use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{Result, Write},
    path::PathBuf,
};

use log::debug;
use rayon::prelude::*;

use crate::io::{FsInput, FsOutput};

/// Processes a [`FsInput`] request in parallel using [`std::fs`] and
/// [`rayon`].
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

/// Copies each `(source, target)` pair in parallel.
pub fn copy(pairs: Vec<(String, String)>) -> Result<FsOutput> {
    pairs.into_par_iter().try_for_each(|(source, target)| {
        fs::copy(PathBuf::from(source), PathBuf::from(target))?;
        Result::Ok(())
    })?;

    Ok(FsOutput::Copy)
}

/// Creates each directory in `paths` in parallel.
pub fn dir_create(paths: BTreeSet<String>) -> Result<FsOutput> {
    paths
        .into_par_iter()
        .try_for_each(|path| fs::create_dir(PathBuf::from(path)))?;

    Ok(FsOutput::DirCreate)
}

/// Reads all entries inside each of the given directory `paths` in
/// parallel.
pub fn dir_read(paths: BTreeSet<String>) -> Result<FsOutput> {
    paths
        .into_par_iter()
        .map(|path| {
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

            Ok((path, children))
        })
        .collect::<Result<BTreeMap<_, _>>>()
        .map(|entries| FsOutput::DirRead { entries })
}

/// Removes each directory in `paths` and all their contents in
/// parallel.
pub fn dir_remove(paths: BTreeSet<String>) -> Result<FsOutput> {
    paths
        .into_par_iter()
        .try_for_each(|path| fs::remove_dir_all(PathBuf::from(path)))?;

    Ok(FsOutput::DirRemove)
}

/// Creates each file in `files` with its associated contents in
/// parallel.
pub fn file_create(files: BTreeMap<String, Vec<u8>>) -> Result<FsOutput> {
    files.into_par_iter().try_for_each(|(path, contents)| {
        let mut file = File::create(PathBuf::from(path))?;
        file.write_all(&contents)
    })?;

    Ok(FsOutput::FileCreate)
}

/// Reads the raw contents of each file in `paths` in parallel.
pub fn file_read(paths: BTreeSet<String>) -> Result<FsOutput> {
    paths
        .into_par_iter()
        .map(|path| fs::read(PathBuf::from(&path)).map(|data| (path, data)))
        .collect::<Result<BTreeMap<_, _>>>()
        .map(|contents| FsOutput::FileRead { contents })
}

/// Removes each file in `paths` in parallel.
pub fn file_remove(paths: BTreeSet<String>) -> Result<FsOutput> {
    paths
        .into_par_iter()
        .try_for_each(|path| fs::remove_file(PathBuf::from(path)))?;

    Ok(FsOutput::FileRemove)
}

/// Renames or moves each `(from, to)` pair in parallel.
pub fn rename(pairs: Vec<(String, String)>) -> Result<FsOutput> {
    pairs
        .into_par_iter()
        .try_for_each(|(from, to)| fs::rename(PathBuf::from(from), PathBuf::from(to)))?;

    Ok(FsOutput::Rename)
}
