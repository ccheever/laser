// Retrieve Swift through the very same generated bindings as the overlay.
#[path = "bridge.rs"]
mod k;

fn main() {
    let mut text = String::new();
    match std::env::args().nth(1).as_deref() {
        Some("date") => k::append(&mut text, |dst| {
            k::at_emit_control_hooks(false, true, false, true, 0, dst)
        }),
        Some("fixed" | "growing") => {
            let growing = std::env::args().nth(1).unwrap() == "growing";
            k::append(&mut text, |dst| k::at_emit_textarea_type(growing, 0, dst))
        }
        _ => panic!("unknown fixture"),
    }
    print!("{text}");
}
