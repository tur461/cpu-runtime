//! # cpu-runtime
//!
//! **Zero‑cost abstraction to run `main` on a Rayon thread pool, with optional Tokio integration.**
//!
//! This crate provides:
//!
//! - A global Rayon thread pool that can be configured once and reused.
//! - The `#[cpu_runtime::main]` proc‑macro (re‑exported from `cpu-runtime-macros`)
//!   that places the user’s `main` function on a Rayon worker thread.
//! - Optional Tokio runtime support (`spawn`, `block_on`, `TokioRuntime`) behind the
//!   `tokio` feature flag, enabling seamless coexistence of CPU‑bound and async work.
//!
//! ## Feature Flags
//!
//! - **`macros`** (default): re‑exports the `#[cpu_runtime::main]` attribute macro.
//! - **`tokio`** : enables the `tokio_rt` module and free functions `spawn`, `block_on`.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use cpu_runtime::main;
//!
//! #[main]
//! fn main() {
//!     // This runs on a Rayon worker thread.
//!     println!("Rayon thread index: {:?}", rayon::current_thread_index());
//! }
//! ```
//!
//! For examples with Tokio, enable the `tokio` feature and see the `examples/` directory.

// Re-export the proc-macro so users only need `use cpu_runtime::main`.
#[cfg(feature = "macros")]
pub use cpu_runtime_macros::main;

#[cfg(feature = "tokio")]
pub mod tokio_rt;
#[cfg(feature = "tokio")]
pub use tokio_rt::*;

use once_cell::sync::OnceCell;
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::sync::Once;

/// A lazy global Rayon thread pool.
///
/// It is initialised on the first call to [`configure_rayon`] and can be
/// retrieved by [`rayon_pool`].
static RAYON_POOL: OnceCell<ThreadPool> = OnceCell::new();

/// Ensures that the pool is configured only once.
static INIT: Once = Once::new();

/// Configure the global Rayon pool.
///
/// This function is normally called by the `#[cpu_runtime::main]` macro,
/// but may be invoked manually for advanced usage. Only the **first** call
/// takes effect; subsequent calls are silently ignored.
///
/// # Arguments
///
/// * `threads` - Desired number of threads for the Rayon pool.  
///   `None` causes Rayon to use its default heuristic (usually one thread
///   per CPU core).
///
/// # Panics
///
/// Panics if the pool cannot be built (e.g., an invalid thread count).
///
/// # Examples
///
/// Basic manual setup (usually you would use the macro instead):
///
/// ```rust
/// use cpu_runtime::{configure_rayon, rayon_pool};
///
/// configure_rayon(Some(4));
/// let pool = rayon_pool();
/// pool.install(|| {
///     // Code running on a Rayon worker thread.
/// });
/// ```
pub fn configure_rayon(threads: Option<usize>) {
    INIT.call_once(|| {
        let mut builder = ThreadPoolBuilder::new();
        if let Some(n) = threads {
            builder = builder.num_threads(n);
        }
        RAYON_POOL
            .set(builder.build().expect("failed to build Rayon pool"))
            .ok();
    });
}

/// Returns a reference to the global Rayon thread pool.
///
/// # Panics
///
/// Panics if [`configure_rayon`] has not been called first. In normal
/// usage with the `#[cpu_runtime::main]` macro this is guaranteed.
///
/// # Example
///
/// ```rust
/// use cpu_runtime::{configure_rayon, rayon_pool};
///
/// configure_rayon(None);
/// let pool = rayon_pool();
/// pool.install(|| {
///     // Use Rayon APIs here.
/// });
/// ```
pub fn rayon_pool() -> &'static ThreadPool {
    RAYON_POOL.get().expect("Rayon pool not initialised")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_configure_rayon_once() {
        // First call sets the pool.
        configure_rayon(Some(2));
        // Second call does nothing and must not panic.
        configure_rayon(Some(8));
        let pool = rayon_pool();
        pool.install(|| {
            // If we got here, the pool is functioning.
        });
    }
}
