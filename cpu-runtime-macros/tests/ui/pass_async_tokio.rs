use cpu_runtime::main;

#[main(tokio)]
async fn main() {
    // Async main with single‑threaded Tokio on the Rayon worker.
    tokio::time::sleep(std::time::Duration::from_millis(0)).await;
    // Also ensure Rayon is available
    let _ = rayon::current_thread_index();
}
