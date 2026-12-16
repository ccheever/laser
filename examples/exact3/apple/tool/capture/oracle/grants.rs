// Exercise the full adapter with the same decoded Value as core-link.
// Change only the arity word of a command to exercise an invalid plan.
#[test]
fn capture_grants() {
    use serde_json::json;
    let schema = exact_pkg_clipboard::schema();
    let original = exact_module_schema::codegen::generate_swift6(&schema, "core", "ExactModules")
        .unwrap().content;
    assert_eq!(original, include_str!(concat!(env!("CAP"), "/expected.swift")));
    assert_eq!(crate::capture_bridge::swift::content("core", "ExactModules").unwrap(), original);
    let mut checked = 0;
    for view in ["text \"Hi\"", "button \"Copy\" press=copy"] {
        let source = format!(
            "component App:\n  action copy:\n    copyText(\"Hi\")\n  view:\n    {view}\n"
        );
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
                assert_eq!(super::clipboard::clipboard_writer(&plan, &manifest), expected);
                assert_eq!(super::clipboard::select(&plan, &manifest, true), expected);
                checked += 2;
            }
        }
    }
    assert_eq!(checked, 128);
}
