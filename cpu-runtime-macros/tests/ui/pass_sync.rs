use cpu_runtime::main;

#[main]
fn main() {
    // This should run inside a Rayon thread.
    // In a UI test we can't assert, but we can call a Rayon function
    // that requires being inside a pool.
    let _ = rayon::current_thread_index();
}
