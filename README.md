# cpu-runtime

**Zero‑cost abstraction to run `main` on a Rayon thread pool, with optional Tokio integration.**

[![Crates.io](https://img.shields.io/crates/v/cpu-runtime)](https://crates.io/crates/cpu-runtime)
[![Docs](https://docs.rs/cpu-runtime/badge.svg)](https://docs.rs/cpu-runtime)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%2FApache--2.0-blue.svg)](LICENSE)

Many applications are **primarily CPU‑bound** (heavy computations, data processing) and only **secondarily async** (occasional I/O, timers, external service calls).  
`cpu-runtime` enables you to write a **sync‑first** entry point that runs directly on a high‑performance Rayon thread pool, while seamlessly integrating Tokio for any unavoidable async work.

## ✨ Features

- **Run `main` on a Rayon worker thread** – immediate access to `rayon::join`, parallel iterators, etc.
- **Zero‑cost when Tokio is not used** – without the `tokio` feature, no async runtime code is compiled.
- **Optional Tokio background runtime** – spawn Tokio tasks on dedicated threads, independent of Rayon’s pool.
- **Async `main` on Rayon** – with `#[main(tokio)]`, an `async fn main` runs on a single‑threaded Tokio inside a Rayon thread.
- **Fine‑grained thread control** – configure Rayon pool size and Tokio worker count via the macro.
- **Proc‑macro attribute** – `#[cpu_runtime::main]` works like `#[tokio::main]`, with zero runtime configuration overhead.

## 📦 Quick Start

Add to your `Cargo.toml`:

```toml
[dependencies]
cpu-runtime = "0.1"
```

By default, you get the macro and Rayon support. To also use Tokio:

```toml
[dependencies]
cpu-runtime = { version = "0.1", features = ["tokio"] }
```

### Minimal example (Rayon only)

```rust
use cpu_runtime::main;

#[main]
fn main() {
    // This runs on a Rayon worker thread
    println!("Rayon thread: {:?}", rayon::current_thread_index());
}
```

### With background Tokio

```rust
use cpu_runtime::main;

#[main(tokio, tokio_workers = 2)]
fn main() {
    let handle = cpu_runtime::spawn(async {
        // some I/O or timer
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        42
    });
    // CPU work on Rayon
    let sum: u64 = (0..1_000_000).sum();
    let answer = cpu_runtime::block_on(handle).unwrap();
    println!("{sum}, {answer}");
}
```

### Async main on Rayon

```rust
use cpu_runtime::main;

#[main(tokio)]
async fn main() {
    // Async code on a single-threaded Tokio, inside a Rayon worker.
    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    let result = rayon::join(|| 1, || 2);
    println!("{:?}", result);
}
```

## ⚙️ Macro Arguments

The `#[cpu_runtime::main]` attribute accepts optional parameters:

| Argument | Effect |
|----------|--------|
| `tokio` | Enables Tokio integration (requires feature `tokio`) |
| `tokio_workers = N` | Number of worker threads for the background Tokio runtime (multi‑thread) |
| `rayon_threads = N` | Number of threads in the global Rayon pool |

**Defaults** – When omitted, Rayon uses its automatic thread count, and the Tokio runtime uses a reasonable default.

## 🧵 How It Works

1. The macro generates a new `fn main()` that:
   - Configures the global Rayon pool with the desired thread count.
   - Calls `rayon_pool().install(|| { … })` so the user’s function executes on a Rayon worker.
   - If `tokio` is specified, it initialises a Tokio runtime (multi‑thread for sync `main`, single‑thread for async `main`) and makes it the default.
2. The `cpu_runtime::spawn` and `cpu_runtime::block_on` functions (when Tokio is enabled) operate on the currently installed Tokio runtime.

This design keeps the two thread pools entirely separate – Rayon for CPU work, Tokio for async I/O – and ensures zero overhead when a feature is not needed.

## 📚 More Examples

See the `examples/` directory:

| Example | Description |
|---------|-------------|
| `no_tokio.rs` | Pure Rayon – demonstrates that `main` runs on a Rayon thread. |
| `cpu_bound.rs` | Sync `main` with background Tokio and Rayon parallel iterators. |
| `mixed_workload.rs` | Multiple Tokio tasks + heavy Rayon work in parallel. |
| `async_on_rayon.rs` | Async `main` on a single‑threaded Tokio, with Rayon `join`. |
| `async_mixed.rs` | Async `main` with multiple Tokio tasks and Rayon computations. |

Run them with:

```bash
cargo run --features tokio --example mixed_workload
```

## 🧪 Testing

The workspace includes:

- **Unit tests** for pool configuration.
- **Integration tests** (sync and Tokio‑dependent, feature‑gated).
- **UI tests** (`trybuild`) that verify the macro’s compile‑time behaviour.

To run all tests:

```bash
cargo test --workspace
cargo test --workspace --features tokio
```

## 🔧 Feature Flags

| Feature | Description |
|---------|-------------|
| `default` | Enables `macros` |
| `tokio`   | Adds Tokio runtime support (`spawn`, `block_on`, `TokioRuntime`) |
| `macros`  | Re‑exports the `#[cpu_runtime::main]` proc macro (included by default) |

## 📄 License

This project is licensed under either of

- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)

at your option.

## 🤝 Contributing

Pull requests, issues, and feature requests are welcome! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.
