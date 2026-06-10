use cpu_runtime::main;

#[main(tokio)]
async fn main() {
    // This async main runs on a single‑threaded Tokio runtime
    // installed on a Rayon worker thread.
    println!(
        "Async main on Rayon thread: {:?}",
        rayon::current_thread_index()
    );

    // 1. Do some async work (e.g. a timer)
    tokio::time::sleep(std::time::Duration::from_millis(5)).await;

    // 2. Perform CPU‑bound work in parallel using Rayon’s join.
    //    This uses the Rayon pool efficiently without borrow issues.
    let (sum1, sum2) = rayon::join(|| (0..500u64).sum::<u64>(), || (500..1000u64).sum::<u64>());
    let total = sum1 + sum2;
    println!("CPU sum via Rayon join: {total}");
}
