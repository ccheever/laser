// Link the real adapters to a deliberately wrong K library. Every Rust
// answer below is measured before the overlay replaces the two modules.
#![allow(dead_code)]
#[path = "at_reference.rs"]
mod original;
#[path = "bridge.in"]
mod at_bridge;
#[path = "gesture.in"]
mod gesture_hooks;
#[path = "control.in"]
mod control_hooks;

#[derive(Default)]
struct SwiftHooks {
    growing_textarea: bool,
    select_control: bool,
    captured_shown: bool,
    canvas_field_events: bool,
    date_picker: bool,
}

fn main() {
    let mut editor = String::new();
    let mut control = String::new();
    let mut pan = String::new();
    let hooks = SwiftHooks {
        growing_textarea: true,
        date_picker: true,
        ..Default::default()
    };
    hooks.emit_textarea_type(&mut editor);
    hooks.emit_control_hooks(&mut control);
    gesture_hooks::emit_pan(&mut pan, true);
    let [plan, _] = original::pan_plans();
    println!("{}", serde_json::json!({
        "emit_pan": pan,
        "emit_textarea_type": editor,
        "emit_control_hooks": control,
        "is_gesture_commit": gesture_hooks::is_gesture_commit(exact_plan::EventKind::Pan),
        "plan_uses_gesture_commits": gesture_hooks::plan_uses_gesture_commits(&plan),
    }));
}
