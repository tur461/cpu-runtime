#[cfg(feature = "tokio")]
mod tokio_tests {
    use cpu_runtime::tokio_rt::TokioRuntime;

    // Helper: simulate a sync main with background Tokio
    #[test]
    fn test_background_tokio_spawn_and_block_on() {
        let rt = TokioRuntime::new(Some(2));
        let _guard = rt.enter();
        // Spawn a Tokio task
        let handle = cpu_runtime::spawn(async {
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            42
        });
        // Block on the handle
        let result = cpu_runtime::block_on(handle).expect("task panicked");
        assert_eq!(result, 42);
    }

    #[test]
    fn test_async_main_on_rayon_thread() {
        cpu_runtime::configure_rayon(None);
        let pool = cpu_runtime::rayon_pool();
        pool.install(|| {
            let rt = TokioRuntime::new_single_threaded();
            let _guard = rt.enter();
            let result = rt.block_on(async {
                let handle = cpu_runtime::spawn(async { "hello" });
                handle.await.unwrap().to_string()
            });
            assert_eq!(result, "hello");
        });
    }

    #[test]
    fn test_tokio_timer_inside_rayon() {
        cpu_runtime::configure_rayon(None);
        let pool = cpu_runtime::rayon_pool();
        pool.install(|| {
            let rt = TokioRuntime::new_single_threaded();
            let _guard = rt.enter();
            let result = rt.block_on(async {
                tokio::time::sleep(std::time::Duration::from_millis(1)).await;
                "done"
            });
            assert_eq!(result, "done");
        });
    }
}
