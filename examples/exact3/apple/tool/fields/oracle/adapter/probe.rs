#[test]
fn check_field_bridge() {
    use exact_apple_tool::selection::{native_hints, native, literal_string};
    let plan = contract::compile("component App:\n  view:\n    text \"Caption\" padding-top=12\n").unwrap();
    assert!(native_hints(&plan));
    assert!(!native(&plan, "Range"));
    let mut seen = false;
    for b in plan.bindings.iter() {
        seen |= literal_string(&plan,b.expr)==Some("Caption");
    }
    assert!(seen);
}
