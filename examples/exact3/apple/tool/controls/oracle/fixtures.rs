// Additional inputs from the two core builds in tests/gestures.rs.
#[path = "../src/build/gesture_hooks.rs"]
mod gesture_hooks;

use exact_apple_tool::root;
use serde_json::json;
use std::fs;

fn main() {
    let tests = root().join("apple/tool/tests");
    let test = include_str!("../tests/gestures.rs");
    let names = test
        .split_once("for name in [")
        .unwrap()
        .1
        .split_once(']')
        .unwrap()
        .0;
    let scratch = tempfile::tempdir().unwrap();
    for literal in names.split(", ") {
        let name: &str = serde_json::from_str(literal).unwrap();
        let mut source = tests.join("gestures").join(name).join("app.contract");
        if name == "spring-links" {
            let app = scratch.path().join(name);
            fs::create_dir_all(app.join("assets")).unwrap();
            fs::copy(&source, app.join("app.contract")).unwrap();
            fs::copy(
                tests.join("list/row_recycle/assets/card.png"),
                app.join("assets/card.png"),
            )
            .unwrap();
            source = app.join("app.contract");
        }
        let plan = contract::compile_path(&source).unwrap();
        let events: Vec<u8> = plan.handlers.iter().map(|h| h.event as u8).collect();
        println!(
            "{}",
            json!({
                "case": name, "events": events,
                "commit": gesture_hooks::plan_uses_gesture_commits(&plan)
            })
        );
    }
}
