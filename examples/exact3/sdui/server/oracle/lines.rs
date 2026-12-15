use exact_sdui_server::JsonlCompiler;

fn lines() {
    let mut samples: Vec<(String, bool, u32)> = [
        "",
        "{bad",
        "true",
        "{}",
        "{\"op\":1}",
        r#"{"op":"typo"}"#,
        r#"{"op":"node","bad":1,"href":"wrong","class":null}"#,
        r#"{"op":"node","style":"x"}"#,
        r#"{"op":"cell","z":true,"a":null}"#,
        r#"{"op":"init","id":"🧪","title":"\uD83D\uDE00"}"#,
        r#"{"op":"init","id":"last","id":"wins"}"#,
        r#"{"op":"init","title":"\uDFFF"}"#,
        r#"{"op":"init","bad":null,"op":"done"}"#,
        "\u{2003}{\"op\":\"init\"}\u{a0}",
    ]
    .into_iter()
    .map(|s| (s.into(), false, 0))
    .collect();
    samples.push((r#"{"op":"bad"}"#.into(), true, 0));
    samples.push((r#"{"op":"patch","bad":null}"#.into(), true, 0));
    samples.push((
        r#"{"op":"node","id":"overflow","kind":"text"}"#.into(),
        false,
        512,
    ));
    for file in [
        include_str!(env!("WIDGETS")),
        include_str!(concat!(env!("RUST_TREE"), "/sdui/server/tests/charts.rs")),
        include_str!(concat!(
            env!("RUST_TREE"),
            "/sdui/server/tests/math_and_diagram.rs"
        )),
        include_str!(concat!(
            env!("RUST_TREE"),
            "/sdui/server/tests/agent_eval.rs"
        )),
    ] {
        for line in file
            .lines()
            .map(str::trim)
            .filter(|s| s.starts_with("{\"op\":") && s.ends_with('}'))
        {
            if !samples.iter().any(|(s, _, _)| s == line) {
                samples.push((line.into(), false, 0))
            }
        }
    }
    for (i, (input, done, nodes)) in samples.iter().enumerate() {
        let mut c = JsonlCompiler::new();
        if *done || *nodes != 0 {
            c.feed_line_checked(r#"{"op":"init","id":"w"}"#).unwrap();
        }
        if *done {
            c.feed_line_checked(r#"{"op":"done"}"#).unwrap();
        }
        for j in 0..*nodes {
            c.feed_line_checked(&format!(
                r#"{{"op":"node","id":"n{j}","parent":"root","kind":"text","text":"x"}}"#
            ))
            .unwrap();
        }
        let result = c.feed_line_checked(input);
        let mut field = "";
        let mut out = vec![];
        let obj = serde_json::from_str::<serde_json::Value>(input.trim()).ok();
        let op = obj
            .as_ref()
            .and_then(|v| v.get("op"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let mut code = if input.trim().is_empty() || (*done && op != "patch") {
            9
        } else {
            0
        };
        if let Err(e) = &result {
            code = match e.code.as_str() {
                "JSON_SYNTAX" => {
                    if e.message == "JSONL line must be a JSON object" {
                        2
                    } else {
                        1
                    }
                }
                "MISSING_FIELD" if e.op.is_empty() => 3,
                "UNKNOWN_OP" => 4,
                "NON_TEXT_SINK" => 5,
                "UNKNOWN_FIELD" => 6,
                "BUDGET_EXCEEDED" if *nodes != 0 => 7,
                _ => 0,
            };
            if code == 5 || code == 6 {
                field = &e.field
            }
        } else if op == "init" && code == 0 {
            out = result.as_ref().unwrap()[0].bytes.clone();
        }
        let tag = if code == 0 {
            CANONICAL_OPS.iter().position(|v| *v == op).unwrap()
        } else {
            0
        };
        test("line",i,format!("ss_check_line(input: {},done: {done},nodes: {nodes},code: {code},tag: {tag},field: {},frame: {})",lit(input),lit(field),bytes(&out)));
    }
    for (i, (kind, v)) in [
        ("number", "32.125"),
        ("number", "-8"),
        ("number", "true"),
        ("bool", "true"),
        ("boolean", "42"),
        ("string", "\"hello🦆\""),
        ("string", "false"),
    ]
    .into_iter()
    .enumerate()
    {
        let input = format!(r#"{{"op":"cell","kind":"{kind}","id":"x","value":{v}}}"#);
        let doc = format!("{{\"op\":\"init\"}}\n{input}\n{{\"op\":\"done\"}}");
        let (frames, _) = JsonlCompiler::compile_document(&doc).unwrap();
        let mut budget = exact_engine_wire::DecodeBudget::sandboxed_widget().track();
        let exact_sdui_wire::Frame::Skeleton { cells, .. } =
            exact_sdui_wire::decode_x3wd(&frames[1].bytes, &mut budget).unwrap()
        else {
            panic!()
        };
        let (tag, value, text) = match &cells[0].init {
            ScalarValue::Number(n) => (0, n.to_bits(), ""),
            ScalarValue::Bool(b) => (1, *b as u64, ""),
            ScalarValue::Str(s) => (2, 0, s.as_str()),
        };
        test(
            "cell",
            i,
            format!(
                "ss_check_cell(input: {},tag: {tag},value: {value},text: {})",
                lit(&input),
                lit(text)
            ),
        );
    }
}

fn syntax_cases() {
    let mut cases = [
        "[",
        "{",
        "\"",
        "tru",
        r#"{"k"0}"#,
        "[1 2]",
        r#"{"a":1 "b":2}"#,
        "truX",
        "]",
        r#""\q""#,
        "01",
        "1e400",
        r#""\uDFFF""#,
        "\"a\nb\"",
        "{bad",
        r#""\uD800\u0041""#,
        "[1,]",
        "true 0",
        r#""\uD800""#,
        "  {\n \"λ\": truX } ",
        r#""\u+000""#,
    ]
    .map(String::from)
    .to_vec();
    cases.push("[".repeat(128));
    for (i, input) in cases.iter().enumerate() {
        let e = JsonlCompiler::new().feed_line_checked(input).unwrap_err();
        assert_eq!(e.code, "JSON_SYNTAX");
        test(
            "syntax",
            i,
            format!(
                "ss_check_syntax(input: {}, message: {})",
                lit(input),
                lit(&e.message)
            ),
        );
    }
}
