use exact_sdui_server::{dry_run_widget, JsonlCompiler, JsonlDiagnostic};
fn messages() {
    for (i, (raw, key, prefix)) in [
        (
            r#"{"op":"series","id":"s","from":"cat","to":1,"x":2,"y":3}"#,
            "from",
            "invalid formula in 'from': ",
        ),
        (
            r#"{"op":"patch","calcs":{"dog":"bad"}}"#,
            "dog",
            "invalid formula for calc 'dog': ",
        ),
        (
            r#"{"op":"node","kind":"text","text":"{bad"}"#,
            "text",
            "invalid interpolation in 'text': ",
        ),
        (
            r#"{"op":"node","kind":"text","when":"bad"}"#,
            "when",
            "invalid visibility formula in 'when': ",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut c = JsonlCompiler::new();
        for line in [
            r#"{"op":"init","id":"w"}"#,
            r#"{"op":"cell","id":"car","value":2}"#,
            r#"{"op":"calc","id":"dog","expr":"car+1"}"#,
            r#"{"op":"done"}"#,
        ] {
            c.feed_line_checked(line).unwrap();
        }
        let mut fresh = JsonlCompiler::new();
        fresh
            .feed_line_checked(r#"{"op":"cell","id":"car","value":2}"#)
            .unwrap();
        let d = if i == 1 {
            c.feed_line_checked(raw)
        } else {
            fresh.feed_line_checked(raw)
        }
        .unwrap_err();
        let cause = d.message.strip_prefix(prefix).unwrap();
        let mut hint = ((cause.len() + 4) as u32).to_le_bytes().to_vec();
        hint.extend(cause.as_bytes());
        let fix = d.fix.as_deref().unwrap_or("");
        hint.extend(fix.as_bytes());
        let b = |s: &str| bytes(s.as_bytes());
        test("seriesmsg",i,format!("ss_check_message(status: {},op: {},key: {},hint: {},code: {},field: {},msg: {},repair: {})",80+i,b(&d.op),b(key),bytes(&hint),b(&d.code),b(&d.field),b(&d.message),b(fix)));
    }
    for i in 0..8 {
        let mut doc = serde_json::json!({"op":"series","id":"s","from":0,"to":1,"x":2,"y":3});
        let field = ["from", "to", "x", "y"][i % 4];
        if i < 4 {
            doc.as_object_mut().unwrap().remove(field);
        } else {
            doc[field] = serde_json::Value::Null;
        }
        let d = JsonlCompiler::new()
            .feed_line_checked(&doc.to_string())
            .unwrap_err();
        let b = |s: &str| bytes(s.as_bytes());
        assert!(d.fix.is_none());
        let status = if i == 0 { 11 } else { 84 + i };
        test("seriesfield",i,format!("ss_check_message(status: {status},op: {},key: {},hint: {},code: {},field: {},msg: {},repair: {})",b(&d.op),b(""),b(""),b(&d.code),b(&d.field),b(&d.message),b("")));
    }
    for (i, (field, value, key)) in [
        ("surfac", "0", "surfac"),
        ("tone", "true", "tone"),
        ("surface", r#""crd""#, "crd"),
        ("tone", r#""mutd""#, "mutd"),
        ("emphasis", r#""captio""#, "captio"),
        ("padding", r#""xss""#, "xss"),
        ("gap", r#""tiny""#, "tiny"),
        ("align", r#""lft""#, "lft"),
    ]
    .into_iter()
    .enumerate()
    {
        let line = format!(r#"{{"op":"node","kind":"text","style":{{"{field}":{value}}}}}"#);
        let d = JsonlCompiler::new().feed_line_checked(&line).unwrap_err();
        let b = |s: &str| bytes(s.as_bytes());
        let fix = b(d.fix.as_deref().unwrap_or(""));
        test("stylemsg",i,format!("ss_check_message(status: {},op: {},key: {},hint: {},code: {},field: {},msg: {},repair: {})",70+i,b(&d.op),b(key),fix,b(&d.code),b(&d.field),b(&d.message),fix));
    }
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
        (50, r#"{"op":"cell"}"#),
        (51, r#"{"op":"table","id":"t"}"#),
        (52, r#"{"op":"row"}"#),
        (54, r#"{"op":"node"}"#),
        (55, r#"{"op":"table","id":"t","cols":[]}"#),
        (56, r#"{"op":"table","id":"t","cols":[12]}"#),
        (57, r#"{"op":"row","table":"missing"}"#),
        (10, r#"{"op":"node","kind":"txet"}"#),
        (10, r#"{"op":"cell","id":"x","kind":"numbrr"}"#),
        (13, r#"{"op":"node","kind":"text","parent":"missing"}"#),
        (15, r#"{"op":"node","kind":"kpi","fmt":"badd"}"#),
        (17, r#"{"op":"node","kind":"select"}"#),
        (53, r#"{"op":"row","table":"t"}"#),
    ]
    .into_iter()
    .enumerate()
    {
        let d = if status == 42 {
            dry_run_widget(raw).diagnostics.remove(0)
        } else {
            let mut compiler = JsonlCompiler::new();
            if status == 53 {
                compiler
                    .feed_line_checked(r#"{"op":"table","id":"t","cols":["v"]}"#)
                    .unwrap();
            }
            compiler.feed_line_checked(raw).unwrap_err()
        };
        let b = |s: &str| bytes(s.as_bytes());
        let obj: serde_json::Value = serde_json::from_str(raw).unwrap_or_default();
        let key = if matches!(status, 10 | 13 | 15 | 17 | 57) {
            obj[&d.field].as_str().unwrap()
        } else if matches!(status, 5 | 6) {
            d.field.as_str()
        } else {
            ""
        };
        let repair = d.fix.as_deref().unwrap_or("");
        let hint = if matches!(status, 4 | 6 | 10 | 13 | 15 | 57) {
            repair
        } else {
            ""
        };
        test("message",i,format!("ss_check_message(status: {status},op: {},key: {},hint: {},code: {},field: {},msg: {},repair: {})",b(&d.op),b(key),b(hint),b(&d.code),b(&d.field),b(&d.message),b(repair)));
    }
    for (i, (raw, key)) in [
        (r#"{"op":"patch","cells":[]}"#, ""),
        (r#"{"op":"patch","calcs":0}"#, ""),
        (r#"{"op":"patch","nodes":false}"#, ""),
        (r#"{"op":"patch","cells":{"cat":1}}"#, "cat"),
        (r#"{"op":"patch","calcs":{"do":1}}"#, "do"),
        (r#"{"op":"patch","nodes":{"αβ":{}}}"#, "αβ"),
        (r#"{"op":"patch","cells":{"car":false}}"#, "car"),
        (r#"{"op":"patch","calcs":{"dog":1}}"#, "dog"),
        (r#"{"op":"patch","nodes":{"α":"bad"}}"#, "α"),
        (r#"{"op":"patch","nodes":{"α":{"tetx":"hi"}}}"#, "tetx"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut c = JsonlCompiler::new();
        for line in [
            r#"{"op":"init","id":"w"}"#,
            r#"{"op":"cell","id":"car","value":2}"#,
            r#"{"op":"calc","id":"dog","expr":"car+1"}"#,
            r#"{"op":"node","id":"α","kind":"text","text":"{dog}"}"#,
            r#"{"op":"done"}"#,
        ] {
            c.feed_line_checked(line).unwrap();
        }
        let d = c.feed_line_checked(raw).unwrap_err();
        let mut hint = Vec::new();
        if i == 9 {
            hint.extend(2u32.to_le_bytes());
            hint.extend("α".as_bytes());
        }
        let fix = d.fix.as_deref().unwrap_or("");
        if i != 6 {
            hint.extend(fix.as_bytes());
        }
        let b = |s: &str| bytes(s.as_bytes());
        test("patchmsg",i,format!("ss_check_message(status: {},op: {},key: {},hint: {},code: {},field: {},msg: {},repair: {})",60+i,b(&d.op),b(key),bytes(&hint),b(&d.code),b(&d.field),b(&d.message),b(fix)));
    }
}
