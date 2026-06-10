use cpu_runtime::main;

#[main] // missing tokio flag, but function is async
async fn main() {
    // This should cause a compilation error because the generated code
    // tries to call Tokio‑related functions without the `tokio` feature.
}
