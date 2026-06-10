# cpu-runtime – Library Documentation

The `cpu-runtime` crate provides the runtime foundation for running the program entry point on a Rayon thread pool with optional Tokio integration.

## Public API

### Rayon Pool Management

- **`pub fn configure_rayon(threads: Option<usize>)`**  
  Configures the global Rayon pool. Only the first call has an effect; subsequent calls are ignored.  
  *Panics* if the Rayon pool fails to build (e.g., invalid thread count).

- **`pub fn rayon_pool() -> &'static rayon::ThreadPool`**  
  Returns a reference to the global Rayon pool. Panics if `configure_rayon` was never called.

### Tokio Integration (`#[cfg(feature = "tokio")]`)

When the `tokio` feature is enabled, the module `cpu_runtime::tokio_rt` and the following free functions become available.

#### `TokioRuntime` Struct

A wrapper around `tokio::runtime::Runtime`.

- **`TokioRuntime::new(worker_threads: Option<usize>) -> Self`**  
  Creates a multi‑thread Tokio runtime with optional worker count.

- **`TokioRuntime::new_single_threaded() -> Self`**  
  Creates a single‑threaded (current‑thread) Tokio runtime.

- **`fn enter(&self) -> tokio::runtime::EnterGuard<'_>`**  
  Makes this runtime the default for the current thread.

- **`fn block_on<F: Future>(&self, future: F) -> F::Output`**  
  Drives the given future to completion on this runtime.

#### Free Functions

- **`pub fn spawn<F>(future: F) -> tokio::task::JoinHandle<F::Output>`**  
  Spawns a future on the currently active Tokio runtime. Panics if no runtime is installed.

- **`pub fn block_on<F: Future>(future: F) -> F::Output`**  
  Blocks on a future using the currently active Tokio runtime handle.

These functions are used directly in user code, e.g.:

```rust
let handle = cpu_runtime::spawn(async { 42 });
let result = cpu_runtime::block_on(handle).unwrap();
```

## Re‑exported Proc Macro

When the `macros` feature is enabled (default), the `#[cpu_runtime::main]` attribute is available directly from `cpu_runtime`. This attribute is defined in the `cpu-runtime-macros` crate. See its [documentation](../cpu-runtime-macros/documentation.md) for details.

## Examples

### Minimal: Sync main on Rayon

```rust
use cpu_runtime::main;

#[main]
fn main() {
    println!("On Rayon worker: {:?}", rayon::current_thread_index());
}
```

### Sync main with background Tokio

```rust
use cpu_runtime::main;

#[main(tokio, tokio_workers = 4)]
fn main() {
    let handle = cpu_runtime::spawn(async {
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        100
    });
    let result = cpu_runtime::block_on(handle).unwrap();
    assert_eq!(result, 100);
}
```

## Thread Safety

- `configure_rayon` uses `std::sync::Once` and `once_cell::sync::OnceCell`, so it is safe to call from multiple threads before the pool is initialised. However, it is intended to be called only by the generated `main` wrapper.
- The Rayon pool is thread‑safe and can be used from any Rayon task.
- The Tokio runtime methods follow Tokio’s own safety guarantees.

## Feature Flags

- **`tokio`** – Enables the Tokio runtime support. Without this feature, no Tokio‑related code is compiled.
- **`macros`** – Re‑exports the proc macro. Enabled by default. Can be disabled if you only need the runtime API without the attribute.

## Compilation Errors

- Attempting to call `spawn` or `block_on` without the `tokio` feature will result in a compile‑time error because the symbols are not available.
- The `#[main]` attribute requires the `macros` feature to be present (it is on by default).

## See Also

- [cpu-runtime-macros documentation](../cpu-runtime-macros/documentation.md)
- [Workspace README](../README.md)
