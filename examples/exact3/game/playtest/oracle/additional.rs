#[test]
fn supplemental_wire_cases() {
    let mut s = new_session();
    for line in [
        r#"{"op":"input","kind":"message","topic":"event","payload_hex":"20ff"}"#,
        r#"{"op":"input","kind":"message","topic":"event","payload_hex":"é"}"#,
        r#"{"op":"input","kind":"flick","from":[0,0]}"#,
        r#"{"op":"input","kind":"flick","from":[0,0],"tick_hz":0}"#,
        r#"{"op":"input","kind":"click_owner","entity":[0,1],"hold_ticks":0}"#,
        r#"{"op":"input","kind":"press","player":256}"#,
        r#"{"op":"batch","steps":[{"op":"batch","steps":[{"op":"step","ticks":1},{"op":"bad"}]},{"op":"observe"}],"stop_on_error":false}"#,
        r#"{"op":"batch","steps":[{"op":"step","ticks":10},false]}"#,
        r#"{"op":"batch","steps":[{"op":"observe"},{"op":"batch","steps":[{"op":"unknown"}]}]}"#,
        r#"{"op":"batch","steps":[],"observe":["events"]}"#,
        r#"{"op":"batch","steps":[{}],"stop_on_error":"no"}"#,
    ] {
        let reply = handle_json_line(&mut s, line);
        assert!(reply.contains("\"ok\""));
    }
    let mask = ObserveMask::FACTS.union(ObserveMask::EVENTS);
    assert!(mask.contains(ObserveMask::FACTS) && mask.is_destructive());
    let _ = s.set_args(&TestArgs::default());
}
