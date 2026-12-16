// Exercise the full adapter with the same decoded Value as core-link.
// Change only the arity word of a command to exercise an invalid plan.
#[test]
fn capture_grants() {
    use serde_json::json;
    let schema = exact_pkg_clipboard::schema();
    let original = exact_module_schema::codegen::generate_swift6(&schema, "core", "ExactModules")
        .unwrap()
        .content;
    assert_eq!(
        original,
        include_str!(concat!(env!("CAP"), "/expected.swift"))
    );
    assert_eq!(
        crate::capture_bridge::swift::content("core", "ExactModules").unwrap(),
        original
    );
    let mut checked = 0;
    let mut state = 0xcafef00d123456u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as usize
    };
    let mut generated = 0;
    let count: usize = std::env::var("CAP_GRANT_CASES").unwrap().parse().unwrap();
    for view in ["text \"Hi\"", "button \"Copy\" press=copy"] {
        let source =
            format!("component App:\n  action copy:\n    copyText(\"Hi\")\n  view:\n    {view}\n");
        let mut plan = contract::compile(&source).unwrap();
        let id = plan.strings.iter().position(|v| v == "copyText").unwrap() as u32;
        let mut op = vec![exact_plan::Opcode::Command as u8];
        op.extend(id.to_le_bytes());
        op.extend(1u16.to_le_bytes());
        let offset = plan.code.windows(op.len()).position(|w| w == op).unwrap();
        for argc in [1u16, 0, 2, u16::MAX] {
            plan.code.to_mut()[offset + 5..offset + 7].copy_from_slice(&argc.to_le_bytes());
            for manifest in [
                json!(null),
                json!({}),
                json!({"grants": "clipboard.write"}),
                json!({"grants": [["clipboard.write"]]}),
                json!({"other": ["clipboard.write"]}),
                json!({"app": {"grants": ["clipboard.write"]}}),
                json!({"grants": [null, "clipboard.write!"]}),
                json!({"grants": [1, "clipboard.write", "clipboard.write"]}),
            ] {
                let expected = exact_apple_stamp::clipboard_writer(&plan, &manifest);
                assert_eq!(
                    super::clipboard::clipboard_writer(&plan, &manifest),
                    expected
                );
                assert_eq!(super::clipboard::select(&plan, &manifest, true), expected);
                checked += 2;
            }
            for _ in 0..count / 8 {
                let key = [
                    "grants", "grants", "Grants", "grants!", "grants", "grants\0", "", "𐐀",
                ][next() % 8];
                let mut values = vec![];
                for _ in 0..next() % 8 {
                    let item = match next() % 9 {
                        0 => json!("clipboard.write"),
                        1 => json!(["clipboard.write"]),
                        2 => json!({"grants":["clipboard.write"]}),
                        3 => json!(null),
                        4 => json!("clipboard.write\0"),
                        5 => json!(false),
                        6 => json!("clipboard.writE"),
                        7 => json!(next()),
                        _ => json!(format!("clipboard.write{}", char::from(next() as u8))),
                    };
                    values.push(item);
                }
                let manifest = json!({(key):values, "ignored":["clipboard.write"]});
                let expected = exact_apple_stamp::clipboard_writer(&plan, &manifest);
                let observed = super::clipboard::clipboard_writer(&plan, &manifest);
                assert_eq!(
                    observed, expected,
                    "case {generated} {view} {argc} {manifest:?}"
                );
                generated += 1;
            }
        }
    }
    assert_eq!(checked, 128);
    assert_eq!(generated, count);
    println!("CAP_GRANTS={checked},{generated}");
}
