use cpu_runtime::main;

#[test]
#[cfg(not(feature = "tokio"))] // run only when tokio is absent; ensures clean separation
fn test_rayon_pool_available_in_sync_main() {
    // Since this is a normal test (not an annotated main), we can't use the macro.
    // Instead we directly test the pool configuration API.
    // The macro’s behaviour is validated in the UI tests.
    cpu_runtime::configure_rayon(None);
    let pool = cpu_runtime::rayon_pool();
    pool.install(|| {
        // Inside the Rayon thread, thread_index() returns Some
        assert!(rayon::current_thread_index().is_some());
    });
}

#[test]
fn test_rayon_spawn_inside_pool() {
    cpu_runtime::configure_rayon(None);
    let pool = cpu_runtime::rayon_pool();
    let result = pool.install(|| {
        // Spawn a Rayon task and join it
        let (a, b) = rayon::join(|| 10, || 20);
        a + b
    });
    assert_eq!(result, 30);
}

#[test]
fn test_pool_thread_count_configuration() {
    // Re‑initialisation is prevented; we can't test directly.
    // But verify that configuration doesn't panic.
    // The pool is already initialised by previous tests, so calling
    // configure again is a no‑op (safe thanks to Once).
    cpu_runtime::configure_rayon(Some(4));
    let pool = cpu_runtime::rayon_pool();
    // We can't inspect thread count, but ensure it's a valid pool.
    pool.install(|| {});
}
