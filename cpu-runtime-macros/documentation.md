# cpu-runtime-macros – Proc Macro Documentation

This crate defines the `#[cpu_runtime::main]` attribute that transforms a user’s `main` function so that it runs on a Rayon thread pool, optionally with a Tokio runtime.

## The `#[cpu_runtime::main]` Attribute

Place the attribute on a function named `main`. It must be either synchronous or asynchronous.

### Supported Arguments

| Argument | Type | Meaning |
|----------|------|---------|
| `tokio` | flag | Enable Tokio integration (requires the `tokio` feature in `cpu-runtime`). |
| `tokio_workers = N` | integer literal | Number of worker threads for the background multi‑thread Tokio runtime. Ignored if `main` is async. |
| `rayon_threads = N` | integer literal | Number of threads in the Rayon global pool. |

All arguments are optional; you can combine them freely.

### Generated Code

The macro parses the attribute and function signature at compile time and generates a new `fn main()` with the required setup.

#### 1. Synchronous `main` without Tokio

```rust
#[main]
fn main() { /* user code */ }
```

Expands to:

```rust
fn main() {
    cpu_runtime::configure_rayon(None);
    let pool = cpu_runtime::rayon_pool();
    pool.install(|| {
        /* user code */
    });
}
```

The user’s code runs inside `rayon::ThreadPool::install`, ensuring it is on a Rayon worker thread.

#### 2. Synchronous `main` with background Tokio

```rust
#[main(tokio, tokio_workers = 2)]
fn main() { /* user code */ }
```

Generates:

```rust
fn main() {
    cpu_runtime::configure_rayon(None);
    let pool = cpu_runtime::rayon_pool();
    pool.install(|| {
        let _tokio_rt = cpu_runtime::tokio_rt::TokioRuntime::new(Some(2));
        let _tokio_guard = _tokio_rt.enter();
        /* user code */
    });
}
```

The Tokio runtime is created with the specified number of worker threads and made the default. The user can call `cpu_runtime::spawn` and `cpu_runtime::block_on` inside.

#### 3. Async `main` with Tokio

```rust
#[main(tokio)]
async fn main() { /* user code */ }
```

Expands to:

```rust
fn main() {
    cpu_runtime::configure_rayon(None);
    let pool = cpu_runtime::rayon_pool();
    pool.install(|| {
        let rt = cpu_runtime::tokio_rt::TokioRuntime::new_single_threaded();
        let _guard = rt.enter();
        rt.block_on(async { /* user code */ });
    });
}
```

Here, the async function is driven by a single‑threaded Tokio runtime that runs inside the Rayon worker. Rayon tasks can still be spawned from within.

### Compile‑Time Errors

The macro performs validation at compile time and emits clear errors in the following cases:

- **Attribute on a function not named `main`**:  
  `error: only the main function can be annotated`

- **Async function without `tokio` flag** (and the `tokio` feature is not enabled):  
  The generated code references `cpu_runtime::tokio_rt::TokioRuntime`, which is unavailable, causing `error[E0433]`. This prevents accidental use of async without Tokio support.

- **Missing `tokio` feature at crate level**:  
  If the `tokio` attribute flag is used but the `cpu-runtime` dependency was not compiled with `features = ["tokio"]`, the same `E0433` error appears.

- **Unrecognised arguments** (e.g., a mistyped name):  
  `error: unexpected attribute argument`

### Examples

**Valid sync:**

```rust
use cpu_runtime::main;

#[main(rayon_threads = 4)]
fn main() {}
```

**Valid async:**

```rust
use cpu_runtime::main;

#[main(tokio)]
async fn main() {
    tokio::time::sleep(std::time::Duration::from_millis(1)).await;
}
```

**Invalid – not `main`:**

```rust
#[main]
fn not_main() {} // compile error
```

**Invalid – async without tokio flag:**

```rust
#[main]
async fn main() {} // compile error (requires tokio)
```

### Interaction with `cpu-runtime` Features

The macro itself does not depend on the `tokio` feature of `cpu-runtime`. It simply generates code that references `cpu_runtime::tokio_rt`. Therefore, the feature must be enabled in the final binary’s dependency resolution, i.e., the user must enable `tokio` on the `cpu-runtime` crate in their `Cargo.toml` when using Tokio.

### Testing the Macro

UI tests (using `trybuild`) are located in `tests/ui/` and verify both successful compilation and expected failure cases.

## See Also

- [cpu-runtime library documentation](../cpu-runtime/documentation.md)
- [Workspace README](../README.md)
