use cpu_runtime::main;

#[main]
fn main() {
    // This runs on a Rayon worker thread
    println!(
        "Running on Rayon thread: {:?}",
        rayon::current_thread_index()
    );

    // Perform two CPU‑bound tasks in parallel using Rayon's join
    let (sum1, sum2) = rayon::join(
        || (0..1_000_000u64).sum::<u64>(),
        || (0..2_000_000u64).sum::<u64>(),
    );

    println!("Sum1: {sum1}, Sum2: {sum2}");
    assert!(sum1 > 0 && sum2 > 0);
}
