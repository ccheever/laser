use exact_core_link as link;
pub fn cases() {
    let mut seen = false;
    for source in [
        "component App\n  view\n    text \"hello\"\n",
        "component App\n  view\n    text \"hi\" color=\"red\"\n",
    ] {
        let p = contract::compile(source).unwrap();
        if let Ok((links, data)) = probes::terminal_parts(&p) {
            let expected = link::emit_terminal_module(&p).unwrap();
            assert_eq!(link::emit_terminal(&p).unwrap(), links);
            println!("{}", serde_json::json!(["terminal", links, data, expected]));
            seen = true;
        }
    }
    assert!(seen);
}
