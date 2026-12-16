#[test]
fn check_field_bridge() {
    use exact_apple_tool::selection::{native_hints, native, literal_string};
    let plan = contract::compile("component App:\n  view:\n    text \"Caption\" padding-top=12\n").unwrap();
    assert!(native_hints(&plan),"unexpected native_hints answer");
    assert!(!native(&plan, "Range"),"unexpected native answer");
    let mut seen = false;
    for b in plan.bindings.iter() {
        seen |= literal_string(&plan,b.expr)==Some("Caption");
    }
    assert!(seen,"unexpected literal_string answer");
    let trace=std::fs::read_to_string(std::env::var_os("FIELDS_TRACE").unwrap()).unwrap_or_default();
    for name in include!("fields_entries.inc") {
        assert!(trace.lines().any(|line|line==name),"missing K call to {name}");
    }
}
