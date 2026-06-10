use cpu_runtime::main;

#[main(tokio, tokio_workers = 2)]
fn main() {
    // Spawn a Tokio task to perform an HTTP request.
    let handle = cpu_runtime::spawn(async {
        let resp = reqwest::get("https://httpbin.org/get")
            .await
            .expect("request failed");
        resp.text().await.expect("failed to read body")
    });

    // While waiting, compute something on Rayon.
    let sum: u64 = (0..1_000_000).sum();
    println!("Rayon sum: {}", sum);

    // Get the response.
    let body = cpu_runtime::block_on(handle).unwrap();
    println!("Response body length: {}", body.len());
}
