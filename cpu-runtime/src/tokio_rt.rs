//! Tokio runtime integration for `cpu-runtime`.
//!
//! This module is available **only** when the `tokio` feature is enabled.
//! It provides:
//!
//! - [`TokioRuntime`] – a thin wrapper around [`tokio::runtime::Runtime`]
//!   with convenient constructors for both multi‑threaded and single‑threaded
//!   (current‑thread) runtimes.
//! - Free functions [`spawn`] and [`block_on`] that operate on the *currently
//!   active* Tokio runtime. These are intended for use inside the user’s
//!   `main` function when the `#[cpu_runtime::main(tokio)]` attribute is
//!   used.
//!
//! # Typical Usage
//!
//! The `#[cpu_runtime::main(tokio)]` macro generates code that creates a
//! `TokioRuntime`, enters it, and (in the case of an `async fn main`) calls
//! `block_on`. User code can then call [`spawn`] to create async tasks on that
//! runtime and [`block_on`] to wait for them from synchronous code.
//!
//! ```rust,no_run
//! use cpu_runtime::main;
//!
//! #[main(tokio, tokio_workers = 2)]
//! fn main() {
//!     let handle = cpu_runtime::spawn(async {
//!         // some async work
//!         42
//!     });
//!     let result = cpu_runtime::block_on(handle).unwrap();
//!     assert_eq!(result, 42);
//! }
//! ```
//!
//! # Important Note
//!
//! Calling [`block_on`] from *within* an async task that is running on the
//! same runtime will cause a panic (“Cannot start a runtime from within a
//! runtime”). In async contexts, simply `.await` the future directly.

use tokio::runtime::{Builder, Runtime};

/// A lightweight wrapper around [`tokio::runtime::Runtime`].
///
/// Provides the two common runtime configurations:
/// - **Multi‑threaded** via [`TokioRuntime::new`] (optional worker count).
/// - **Single‑threaded** via [`TokioRuntime::new_single_threaded`] (current thread).
///
/// Both constructors enable I/O, timers, and other Tokio features
/// (`enable_all()`).
///
/// # Examples
///
/// Create a multi‑threaded runtime with 4 workers and use it:
///
/// ```rust
/// use cpu_runtime::tokio_rt::TokioRuntime;
///
/// let rt = TokioRuntime::new(Some(4));
/// let _guard = rt.enter();
/// // The current thread now has a Tokio runtime installed.
/// ```
pub struct TokioRuntime {
    rt: Runtime,
}

impl TokioRuntime {
    /// Create a multi‑threaded Tokio runtime.
    ///
    /// If `worker_threads` is `Some(n)`, the runtime will use exactly `n`
    /// worker threads. If `None`, Tokio’s default heuristic is used (typically
    /// one thread per CPU core).
    ///
    /// # Panics
    ///
    /// Panics if the runtime cannot be created (e.g., because of invalid
    /// configuration).
    ///
    /// # Example
    ///
    /// ```rust
    /// use cpu_runtime::tokio_rt::TokioRuntime;
    ///
    /// let rt = TokioRuntime::new(Some(2));
    /// let _guard = rt.enter();
    /// // Ready to spawn async tasks.
    /// ```
    pub fn new(worker_threads: Option<usize>) -> Self {
        let mut builder = Builder::new_multi_thread();
        builder.enable_all();
        if let Some(n) = worker_threads {
            builder.worker_threads(n);
        }
        Self {
            rt: builder
                .build()
                .expect("failed to build multi‑thread Tokio runtime"),
        }
    }

    /// Create a single‑threaded (current‑thread) Tokio runtime.
    ///
    /// This runtime runs on the **current** thread only and is suitable for
    /// `async fn main` use cases, where the entire async function is driven
    /// inside a Rayon worker thread.
    ///
    /// # Panics
    ///
    /// Panics if the runtime cannot be created.
    ///
    /// # Example
    ///
    /// ```rust
    /// use cpu_runtime::tokio_rt::TokioRuntime;
    ///
    /// let rt = TokioRuntime::new_single_threaded();
    /// let _guard = rt.enter();
    /// rt.block_on(async {
    ///     // This async block runs on the current thread.
    /// });
    /// ```
    pub fn new_single_threaded() -> Self {
        let mut builder = Builder::new_current_thread();
        builder.enable_all();
        Self {
            rt: builder
                .build()
                .expect("failed to build current‑thread Tokio runtime"),
        }
    }

    /// Make this runtime the **default** Tokio runtime for the current thread.
    ///
    /// This is necessary before calling [`spawn`] or [`block_on`] because those
    /// free functions rely on the runtime being installed via
    /// `tokio::runtime::Handle::current()`.
    ///
    /// The returned `EnterGuard` must be kept alive for the duration of any
    /// Tokio operations. Typically it is bound to a `_guard` variable.
    pub fn enter(&self) -> tokio::runtime::EnterGuard<'_> {
        self.rt.enter()
    }

    /// Run a future to completion on this runtime.
    ///
    /// This is a convenience method equivalent to
    /// `self.rt.block_on(future)`. It is used by the proc‑macro for
    /// async `main` functions.
    pub fn block_on<F: std::future::Future>(&self, future: F) -> F::Output {
        self.rt.block_on(future)
    }
}

// ---------- Free helper functions (used by user code) ----------

/// Spawn a new asynchronous task onto the **currently active** Tokio runtime.
///
/// This function is a thin wrapper around [`tokio::task::spawn`] that uses
/// the runtime handle obtained from [`tokio::runtime::Handle::current()`].
/// Therefore, a Tokio runtime **must** have been entered on the current
/// thread (via [`TokioRuntime::enter`] or the macro‑generated code) before
/// calling this function.
///
/// # Panics
///
/// Panics if no Tokio runtime has been entered on the current thread. To
/// avoid this, ensure that you have `_guard` from `rt.enter()` alive.
///
/// # Examples
///
/// ```rust
/// use cpu_runtime::tokio_rt::{TokioRuntime, spawn, block_on};
///
/// let rt = TokioRuntime::new_single_threaded();
/// let _guard = rt.enter();
///
/// let handle = spawn(async { 42 });
/// let result = block_on(handle).unwrap();
/// assert_eq!(result, 42);
/// ```
pub fn spawn<F>(future: F) -> tokio::task::JoinHandle<F::Output>
where
    F: std::future::Future + Send + 'static,
    F::Output: Send + 'static,
{
    tokio::task::spawn(future)
}

/// Run a future to completion, blocking the current thread.
///
/// Uses the currently active Tokio runtime handle (obtained via
/// [`tokio::runtime::Handle::current()`]). This function is meant for
/// synchronous code that needs to wait for an async task to finish, **not**
/// for use inside an `async` context. If called from within an async task
/// that is running on the same runtime, it will panic with the message
/// “Cannot start a runtime from within a runtime.”
///
/// # Panics
///
/// - Panics if no Tokio runtime is installed on the current thread.
/// - Panics if called from within an async task running on the **same**
///   runtime (re‑entrant blocking is not allowed).
///
/// # Examples
///
/// ```rust
/// use cpu_runtime::tokio_rt::{TokioRuntime, spawn, block_on};
///
/// let rt = TokioRuntime::new_single_threaded();
/// let _guard = rt.enter();
///
/// let handle = spawn(async { "hello".to_string() });
/// let msg = block_on(handle).unwrap();
/// assert_eq!(msg, "hello");
/// ```
pub fn block_on<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Handle::current().block_on(future)
}
