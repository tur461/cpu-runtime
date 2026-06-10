use cpu_runtime::main;

#[main]
fn not_main() {
    // This should cause a compile error because the attribute is only
    // allowed on `fn main()`.
}
