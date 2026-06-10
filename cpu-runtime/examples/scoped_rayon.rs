use cpu_runtime::main;

#[main(rayon_threads = 4)]
fn main() {
    // The main function runs on one of the 4 Rayon threads.
    println!("Main thread index: {:?}", rayon::current_thread_index());

    let mut results = vec![0; 8];

    // Use rayon::scope for structured parallelism.
    rayon::scope(|s| {
        for (i, res) in results.iter_mut().enumerate() {
            s.spawn(move |_| {
                // Each closure runs on a Rayon worker thread.
                *res = i * i;
                println!(
                    "Element {} computed on thread {:?}",
                    i,
                    rayon::current_thread_index()
                );
            });
        }
    });

    println!("Results: {:?}", results);
}
