use cpu_runtime::main;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

#[main(tokio, tokio_workers = 2, rayon_threads = 4)]
fn main() {
    // This sync main runs on one of the 4 Rayon worker threads.
    println!(
        "Main runs on Rayon thread index: {:?}",
        rayon::current_thread_index()
    );

    // --- Tokio tasks (run on 2 dedicated background threads) ---
    let tokio_handles: Vec<_> = (0..5)
        .map(|i| {
            cpu_runtime::spawn(async move {
                // Simulate async work with variable delays.
                tokio::time::sleep(std::time::Duration::from_millis(10 * (i + 1))).await;
                println!("Tokio task {} finished", i);
            })
        })
        .collect();

    // --- Rayon tasks (run on the 4 Rayon threads, including the current one) ---
    let cpu_result: u64 = (0..100u64)
        .into_par_iter()
        .map(|x| {
            // Show which Rayon thread processes this element (only first few).
            if x % 25 == 0 {
                println!(
                    "Rayon processing element {} on thread {:?}",
                    x,
                    rayon::current_thread_index()
                );
            }
            x * x
        })
        .sum();
    println!("Rayon computed sum of squares: {}", cpu_result);

    // Wait for all Tokio tasks to complete (without blocking the Rayon pool).
    for handle in tokio_handles {
        cpu_runtime::block_on(handle).expect("Tokio task panicked");
    }

    println!("All work finished.");
}
