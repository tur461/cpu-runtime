use cpu_runtime::main;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[main(tokio, tokio_workers = 2)]
fn main() {
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    // Spawn a long-running Tokio task.
    let handle = cpu_runtime::spawn(async move {
        while r.load(Ordering::SeqCst) {
            // Simulate periodic work.
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            println!("Tokio background task heartbeat");
        }
        println!("Tokio task shutting down gracefully");
        42
    });

    // Do some Rayon work.
    let sum: u64 = (0..500_000).into_par_iter().sum();
    println!("Rayon sum: {}", sum);

    // Signal shutdown.
    running.store(false, Ordering::SeqCst);

    // Wait for the Tokio task to finish.
    let result = cpu_runtime::block_on(handle).unwrap();
    println!("Tokio task returned: {}", result);
}

// Add Rayon parallel iterator import.
use rayon::iter::{IntoParallelIterator, ParallelIterator};
