use cpu_runtime::main;
use std::sync::atomic::{AtomicU64, Ordering};

#[main(tokio, tokio_workers = 2, rayon_threads = 4)]
fn main() {
    // Spawn a few Tokio tasks
    let handles: Vec<_> = (0..3)
        .map(|i| {
            cpu_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                format!("Tokio task {}", i)
            })
        })
        .collect();

    // Use AtomicU64 to collect results from parallel Rayon tasks
    let shared_sum = AtomicU64::new(0);
    rayon::scope(|s| {
        for _ in 0..4 {
            s.spawn(|_| {
                let partial: u64 = (0..500_000).sum();
                shared_sum.fetch_add(partial, Ordering::SeqCst);
                println!("Rayon task computed partial sum: {}", partial);
            });
        }
    });

    println!(
        "Total sum from Rayon tasks: {}",
        shared_sum.load(Ordering::SeqCst)
    );

    // Wait for Tokio tasks
    for handle in handles {
        let msg = cpu_runtime::block_on(handle).unwrap();
        println!("{}", msg);
    }

    println!("All tasks complete.");
}
