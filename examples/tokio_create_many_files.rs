//! Example: create many files asynchronously and report how long it
//! takes.
//!
//! Run with:
//!
//! ```sh
//! N=1000 cargo run --example tokio_create_many_files --features tokio
//! ```

#![cfg(feature = "tokio")]

use std::{
    env,
    io::{Write, stdin, stdout},
    time::Instant,
};

use io_fs::{
    coroutines::file_create::{FsFileCreate, FsFileCreateResult},
    runtimes::tokio::handle,
};
use tempfile::tempdir;

#[tokio::main]
async fn main() {
    let _ = env_logger::try_init();

    let tmp = tempdir().unwrap();
    let root = tmp.path().display().to_string();

    let n: usize = match env::var("N") {
        Ok(n) => n.parse().unwrap(),
        Err(_) => read_line("How many temp files to create?").parse().unwrap(),
    };

    let start = Instant::now();

    let mut arg = None;
    let mut create = FsFileCreate::new((0..n).map(|i| (format!("{root}/{i}"), *b"Hello, world!")));

    loop {
        match create.resume(arg.take()) {
            FsFileCreateResult::Ok => break,
            FsFileCreateResult::Io(input) => arg = Some(handle(input).await.unwrap()),
            FsFileCreateResult::Err(err) => panic!("{err}"),
        }
    }

    let duration = start.elapsed();

    println!("Created {n} temp files in {duration:?}!");
}

fn read_line(prompt: &str) -> String {
    print!("{prompt} ");
    stdout().flush().unwrap();
    let mut line = String::new();
    stdin().read_line(&mut line).unwrap();
    line.trim().to_owned()
}
