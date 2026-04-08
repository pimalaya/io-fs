//! Collection of filesystem runtimes.
//!
//! A runtime contains all the I/O logic, and is responsible for
//! processing [`FsInput`] requests emitted by [coroutines] and
//! returning the corresponding [`FsOutput`].
//!
//! If you miss a runtime matching your requirements, you can easily
//! implement your own by taking example on the existing ones. PRs are
//! welcomed!
//!
//! [`FsInput`]: crate::io::FsInput
//! [`FsOutput`]: crate::io::FsOutput
//! [coroutines]: crate::coroutines

#[cfg(feature = "rayon")]
pub mod rayon;
#[cfg(feature = "std")]
pub mod std;
#[cfg(feature = "tokio")]
pub mod tokio;
#[cfg(feature = "tokio-par")]
pub mod tokio_par;
