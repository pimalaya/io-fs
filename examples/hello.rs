//! # Hello
//!
//! A coroutine reading a configuration file, run on an application whose
//! fs module answers from canned files. README.md shows this file as is.

use io_free::{app, io::Io, run::Run, vocab::Yields};
use io_fs::{FsAsk, FsError, file::FsFileRead, path::FsPathMeta};

/// The protocol: no filesystem, no runtime, only requests.
async fn config<V>(io: Io<V>, path: &str) -> Result<String, FsError>
where
    V: Yields<FsPathMeta> + Yields<FsFileRead>,
{
    let meta = io.path_meta(path).await?;
    println!("  {path}: {} bytes", meta.len);

    let bytes = io.file_read(path).await?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// The fs module: canned files here, `std::fs` (io-fs-std) elsewhere.
mod canned {
    use io_free::{
        app::{self, Serve},
        buffer::HostBuffers,
        pump::Answer,
        vocab::Yields,
    };
    use io_fs::{
        Fs, FsError, FsSlot, FsYield,
        file::FsFileRead,
        path::{FsKind, FsMeta, FsPath, FsPathMeta},
    };

    pub struct Canned(&'static [(&'static str, &'static [u8])]);

    impl Canned {
        fn find(&self, path: &FsPath) -> Option<&'static [u8]> {
            let file = self.0.iter().find(|(name, _)| path == name);
            file.map(|(_, bytes)| *bytes)
        }
    }

    impl app::Module<'_> for Canned {
        type Vocab = Fs;
        type View = ();

        fn new((): ()) -> Self {
            Self(&[("config.toml", b"greeting = \"hello\"\n")])
        }
    }

    impl<V: Yields<FsPathMeta> + Yields<FsFileRead>> Serve<Fs, V> for Canned {
        fn serve<B: HostBuffers>(&mut self, ask: FsYield, answer: Answer<'_, V, B>) {
            match ask {
                FsYield::PathMeta(path) => {
                    println!("> meta {path}");
                    match self.find(&path) {
                        None => answer.fail::<FsPathMeta>(FsError::NotFound),
                        Some(bytes) => {
                            let meta = FsMeta {
                                kind: FsKind::File,
                                len: bytes.len() as u64,
                                modified: None,
                                inode: 0,
                            };
                            answer.reply(<V as Yields<FsPathMeta>>::reply(Ok(meta)));
                        }
                    }
                }
                FsYield::FileRead(path) => {
                    println!("> read {path}");
                    match self.find(&path) {
                        None => answer.fail::<FsFileRead>(FsError::NotFound),
                        Some(bytes) => {
                            let bytes = Ok(bytes.to_vec());
                            answer.reply(<V as Yields<FsFileRead>>::reply(bytes));
                        }
                    }
                }
                _ => unimplemented!(),
            }
        }
    }

    pub type Module<'a> = Canned;
    pub type Slot = FsSlot;
}

app! {
    fs: canned;
}

fn main() {
    let mut app = App::new(&());
    let config = app.run(|io| config(io, "config.toml"));
    print!("< {}", config.unwrap());
}
