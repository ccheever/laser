use exact_sdui_server::{dry_run_widget, JsonlCompiler, JsonlDiagnostic};
fn messages() {
    for (i, (line, code, op, key, msg, fix)) in [
        (0, "", "", "", "", None),
        (
            1,
            "NON_TEXT_SINK",
            "node",
            "href",
            "invalid",
            Some("remove"),
        ),
        (12, "UNKNOWN_KIND", "cell", "kind", "測試", Some("")),
        (350, "CYCLIC_PARENT", "node", "parent", "incorrect", None),
        (
            usize::MAX,
            "CYCLE_DETECTED",
            "patch",
            "calcs",
            "bad",
            Some("edit"),
        ),
        (123456, "BUDGET_EXCEEDED", "table", "cols", "\t\n", None),
    ]
    .into_iter()
    .enumerate()
    {
        let d = JsonlDiagnostic::new(line, op, key, code, msg, fix.map(str::to_owned));
        let b = |s: &str| bytes(s.as_bytes());
        let tag = wire(d.clone());
        test("display",i,format!("ss_check_display(line: {line},op: {},key: {},code: {},text: {},fix: {},present: {},tag: {tag},expected: {})",b(op),b(key),b(code),b(msg),b(fix.unwrap_or("")),fix.is_some(),b(&d.to_string())));
    }
    for (i, (status, raw)) in [
        (2, "[]"),
        (3, "{}"),
        (4, r#"{"op":"nide"}"#),
        (5, r#"{"op":"node","href":"x"}"#),
        (5, r#"{"op":"node","style":"x"}"#),
        (6, r#"{"op":"node","typo":"x"}"#),
        (6, r#"{"op":"cell","knd":"x"}"#),
        (16, r#"{"op":"done"}"#),
        (42, ""),
    ]
    .into_iter()
    .enumerate()
    {
        let d = if status == 42 {
            dry_run_widget(raw).diagnostics.remove(0)
        } else {
            JsonlCompiler::new().feed_line_checked(raw).unwrap_err()
        };
        let b = |s: &str| bytes(s.as_bytes());
        let key = if matches!(status, 5 | 6) {
            d.field.as_str()
        } else {
            ""
        };
        let repair = d.fix.as_deref().unwrap_or("");
        let hint = if matches!(status, 4 | 6) { repair } else { "" };
        test("message",i,format!("ss_check_message(status: {status},op: {},key: {},hint: {},code: {},field: {},msg: {},repair: {})",b(&d.op),b(key),b(hint),b(&d.code),b(&d.field),b(&d.message),b(repair)));
    }
}
