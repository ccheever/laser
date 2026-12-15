#[cfg(adapted)]
extern crate g2_native as g2;
#[path = "src/refusal.rs"]
mod refusal;
fn capture(id: u32, call: impl FnOnce() + std::panic::UnwindSafe) {
    let panic = std::panic::catch_unwind(call).unwrap_err();
    let message = panic
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| panic.downcast_ref::<&str>().copied())
        .unwrap();
    println!("{id} {message}");
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    // calls
}
