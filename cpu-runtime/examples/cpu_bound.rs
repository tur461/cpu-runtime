use cpu_runtime::main;
use rayon::iter::{IntoParallelIterator, ParallelIterator}; // both traits needed

#[main(tokio, tokio_workers = 4)]
fn main() {
    // Spawn a lightweight async task on the background Tokio runtime
    let handle = cpu_runtime::spawn(async {
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        42
    });

    // CPU-bound work using Rayon’s parallel iterator
    let cpu_result: u64 = (0..1_000_000u64).into_par_iter().sum();
    println!("CPU result: {cpu_result}");

    // Wait for the async task
    let async_result = cpu_runtime::block_on(handle).expect("Tokio task panicked");
    println!("Async result: {async_result}");

    assert_eq!(async_result, 42);
}
