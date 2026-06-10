use cpu_runtime::main;

#[main(tokio, rayon_threads = 4)]
async fn main() {
    // Async main on a single-thread Tokio, inside a Rayon worker.
    println!(
        "Async main on Rayon thread: {:?}",
        rayon::current_thread_index()
    );

    // Spawn several Tokio tasks that will run concurrently.
    let tasks: Vec<_> = (1..=5)
        .map(|i| {
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(20 * i)).await;
                i * 10
            })
        })
        .collect();

    // While those tasks are running, do some CPU-heavy work using Rayon.
    let (sum_a, sum_b) = rayon::join(
        || (0..1_000_000u64).sum::<u64>(),
        || (0..2_000_000u64).sum::<u64>(),
    );
    println!("Rayon results: a={}, b={}", sum_a, sum_b);

    // Await all Tokio tasks and collect results.
    for task in tasks {
        let result = task.await.unwrap();
        println!("Tokio task result: {}", result);
    }
}
