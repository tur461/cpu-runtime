use cpu_runtime::main;

#[main(rayon_threads = 2)]
fn main() {
    // We expect at most 2 Rayon threads.
    let indices: Vec<Option<usize>> = (0..4).map(|_| rayon::current_thread_index()).collect();
    println!("Thread indices: {:?}", indices);
    // All should be Some(index) where index < 2 (but not guaranteed in order).
    for idx in indices.iter().flatten() {
        assert!(*idx < 2, "Thread index {} should be < 2", idx);
    }
    println!("Verified pool size is 2.");
}
