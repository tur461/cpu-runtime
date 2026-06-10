use cpu_runtime::main;

#[main(tokio, rayon_threads = 4)]
async fn main() {
    // This async main runs on a single-threaded Tokio runtime,
    // installed on a Rayon worker thread (one of 4).
    println!(
        "Async main on Rayon thread: {:?}",
        rayon::current_thread_index()
    );

    // Spawn several Tokio tasks (they run on the same single Tokio thread
    // cooperatively, but we can still run Rayon work in parallel).
    let tokio_tasks: Vec<_> = (0..3)
        .map(|i| {
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                format!("Tokio task {}", i)
            })
        })
        .collect();

    // While Tokio tasks are pending, run heavy CPU work on the Rayon pool.
    // Because we are inside a Rayon thread, we can use `rayon::join` directly.
    let (result_a, result_b) = rayon::join(
        || {
            // Simulate one CPU‑bound computation.
            (0..500_000u64).sum::<u64>()
        },
        || {
            // Another independent computation.
            (0..1_000_000u64).sum::<u64>()
        },
    );
    println!("Rayon results: a = {result_a}, b = {result_b}");

    // Wait for all Tokio tasks and print their results.
    for task in tokio_tasks {
        match task.await {
            Ok(msg) => println!("{msg}"),
            Err(e) => eprintln!("Tokio task failed: {e}"),
        }
    }

    println!("All done.");
}
