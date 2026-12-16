// Produce whole Plan images using only the pinned public Rust API.
use exact_plan::{TypeKind, Value, builder::PlanBuilder};
fn main() {
    let mut b = PlanBuilder::new(0xdeadbeef, 0x1234);
    let number = b.primitive(TypeKind::Number);
    let string = b.primitive(TypeKind::String);
    let source = b.source("weather", &[string], number);
    b.module(
        source,
        ("com.example.weather", "weather-package"),
        "weather",
        true,
        false,
        "request",
        "sync",
        "",
    );
    let body = b.constant(&Value::Unit);
    let action = b.action("lookup", &[], &[], body);
    b.tool(
        "lookup",
        "reads",
        [true, false, true],
        "Read weather",
        action,
        [None, None, None],
    );
    b.node(0, None, None, 0, &[], &[], None);
    let mut p = b.finish().unwrap();
    for (action, arg, text) in [
        (1, 65535, "fresh hatch"),
        (2, 0, r#"{"weather":"sunny"}"#),
        (3, 0, r#"{"intents":["lookup"]}"#),
        (1, 0, "lookup"),
    ] {
        let before = p.encode();
        match action {
            1 => p.add_hatch(text, arg as u16),
            2 => p.set_module_substitute(arg, text),
            _ => p.set_tool_face(arg, text),
        }
        let after = p.encode();
        assert!(exact_plan::Plan::decode(&after).is_ok());
        println!("{}", serde_json::json!([before, action, arg, text, after]));
    }
}
