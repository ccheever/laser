// Only linked into the short controls. The generated binding sets this
// after a successful native call. Require its first consumer to see a
// different answer from the independent Rust expression on that input.
static CHANGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn observe<T: PartialEq + std::fmt::Debug + ?Sized>(actual: &T, rust: &T) {
    if CHANGED.load(std::sync::atomic::Ordering::Relaxed) {
        let answer = if cfg!(rust_answer) {rust} else {actual};
        assert_ne!(answer, rust, "consumer returned the Rust answer");
        eprintln!("consumer observed {}", std::env::var("CHANGE_PUBLICATION").unwrap());
        std::process::exit(17);
    }
    std::assert_eq!(actual, rust);
}
macro_rules! assert_eq {
    ($actual:expr, $rust:expr $(, $($message:tt)*)?) => {{
        crate::observe(&$actual, &$rust);
    }}
}
