#[test]
fn ui() {
    let t = trybuild::TestCases::new();
    t.pass("tests/ui/pass_sync.rs");
    t.pass("tests/ui/pass_async_tokio.rs");
    t.compile_fail("tests/ui/fail_no_tokio_async.rs");
    t.compile_fail("tests/ui/fail_bad_signature.rs");
}
