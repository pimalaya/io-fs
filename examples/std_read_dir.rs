//! Example: read a directory synchronously.
//!
//! Run with:
//!
//! ```sh
//! DIR=/tmp cargo run --example std_read_dir --features std
//! ```

#![cfg(feature = "std")]

use std::{
    env,
    io::{Write, stdin, stdout},
};

use io_fs::{
    coroutines::dir_read::{FsDirRead, FsDirReadResult},
    runtimes::std::handle,
};

fn main() {
    let _ = env_logger::try_init();

    let path: String = match env::var("DIR") {
        Ok(dir) => dir,
        Err(_) => read_line("Directory to read?"),
    };

    let mut arg = None;
    let mut read = FsDirRead::new([&path]);

    let entries = loop {
        match read.resume(arg.take()) {
            FsDirReadResult::Ok(entries) => break entries,
            FsDirReadResult::Io(input) => arg = Some(handle(input).unwrap()),
            FsDirReadResult::Err(err) => panic!("{err}"),
        }
    };

    for (dir, children) in &entries {
        println!("Entries inside {dir}:");
        for child in children {
            println!(" - {child}");
        }
    }
}

fn read_line(prompt: &str) -> String {
    print!("{prompt} ");
    stdout().flush().unwrap();
    let mut line = String::new();
    stdin().read_line(&mut line).unwrap();
    line.trim().to_owned()
}
