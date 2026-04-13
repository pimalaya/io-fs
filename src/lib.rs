#![cfg_attr(
    all(
        not(feature = "std"),
        not(feature = "rayon"),
        not(feature = "tokio"),
        not(feature = "tokio-par")
    ),
    no_std
)]
#![cfg_attr(docsrs, feature(doc_cfg, doc_auto_cfg))]
#![doc = include_str!("../README.md")]

extern crate alloc;

pub mod coroutines;
pub mod io;
pub mod runtimes;
