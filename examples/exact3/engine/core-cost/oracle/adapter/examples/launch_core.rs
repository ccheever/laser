#[allow(dead_code)]
#[path = "hello_core.rs"]
mod hello;
#[path = "launch/report.rs"]
mod report;
fn main() {
    report::launch();
}
