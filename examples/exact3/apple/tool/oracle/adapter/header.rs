// The one build-time result replaces a Rust const. All functions remain
// runtime calls in the library, including the Swift template writers.
#[path = "bridge.rs"]
mod k;
fn main() {
    let mut header = String::new();
    k::append(&mut header, |dst| k::at_gesture_bridge_c_header(0, dst));
    print!("{header}");
}
