#[allow(dead_code)]
#[path = "hello_core.rs"]
mod hello;
#[path = "launch/report.rs"]
mod report;
fn main() {
    // The Rust entry binds the single open effect to its product type.
    report::launch(hello::open);
}
