use cpu_runtime::main;

#[main(tokio, tokio_workers = 2)]
fn main() {
    // Spawn a task that might fail.
    let handle = cpu_runtime::spawn(async {
        // Simulate an error.
        if true {
            Err("something went wrong")
        } else {
            Ok(42)
        }
    });

    // Do Rayon work.
    let _: Vec<u64> = (0..100).collect();

    // Block on the task and handle the error.
    match cpu_runtime::block_on(handle) {
        Ok(Ok(value)) => println!("Success: {}", value),
        Ok(Err(e)) => println!("Task error: {}", e),
        Err(join_err) => println!("Join error: {}", join_err),
    }
}
