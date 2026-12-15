fn documents() {
    let mut inputs = vec![];
    for file in ["widgets", "charts", "math_and_diagram"] {
        let path = std::path::PathBuf::from(env!("WIDGETS")).with_file_name(format!("{file}.rs"));
        let body = std::fs::read_to_string(path).unwrap();
        let mut group = String::new();
        for line in body.lines().map(str::trim) {
            if line.starts_with("{\"op\":") && line.ends_with('}') {
                group.push_str(line);
                group.push('\n');
            } else if !group.is_empty() {
                inputs.push(std::mem::take(&mut group));
            }
        }
    }
    let agent = include_str!(concat!(
        env!("RUST_TREE"),
        "/sdui/server/tests/agent_eval.rs"
    ));
    let demo = include_str!(concat!(env!("RUST_TREE"), "/sdui/server/src/demo.rs"));
    for (src, marker) in [
        (agent, "let base = concat!("),
        (agent, "let broken_widget = concat!("),
        (agent, "let empirical_widget = concat!("),
        (agent, "let bad_series = concat!("),
        (agent, "let huge_max_series = concat!("),
        (demo, "pub fn build_mortgage_x3wd()"),
        (demo, "pub fn build_quiz_x3wd()"),
    ] {
        let part = src
            .split_once(marker)
            .unwrap()
            .1
            .split_once("\n    );")
            .unwrap()
            .0;
        let mut input = String::new();
        for line in part.lines().map(str::trim).filter(|l| l.starts_with("\"{")) {
            input.push_str(&serde_json::from_str::<String>(line.trim_end_matches(',')).unwrap())
        }
        assert!(!input.is_empty());
        if marker == "let base = concat!(" {
            for line in agent
                .lines()
                .filter(|l| l.contains(r#"{\"op\":\"patch\""#))
                .take(4)
            {
                let from = line.find("\"{").unwrap();
                let to = line.rfind('"').unwrap();
                input.push_str(&serde_json::from_str::<String>(&line[from..=to]).unwrap());
                input.push('\n');
            }
        }
        inputs.push(input);
    }
    inputs.push(
        r#"{"op":"done"}
{"op":"init"}
{"op":"node","kind":"text","onClick":{}}
{"op":"node","kind":"slidr"}
{"op":"node","kind":"text","fmt":"USDx"}
{"op":"node","kind":"text","style":{"surface":"crad"}}
{"op":"node","kind":"select"}
{"op":"node","kind":"button","parent":"missing"}
{"op":"cell","id":"x","value":4}
{"op":"node","id":"a","kind":"text","text":"{x}","min":3,"when":"x > 1"}
{"op":"done"}
{"op":"patch","nodes":{"a":{"text":"hi","label":"ok","min":9,"placeholder":"Hi","when":"x > 3"}}}
{"op":"patch","cells":{"x":6},"nodes":{"a":{"href":"x"}}}
{"op":"patch","cells":{"x":1}}
{"op":"cell","id":"ignored"}
"#
        .into(),
    );
    for (i, input) in inputs.into_iter().enumerate() {
        let mut c = JsonlCompiler::new();
        let mut trace = vec![];
        for line in input.lines() {
            let (code, frames, fix) = match c.feed_line_checked(line) {
                Ok(frames) => (0, frames, String::new()),
                Err(e) => {
                    let code = match e.code.as_str() {
                        "JSON_SYNTAX" => 1,
                        "MISSING_FIELD" => 3,
                        "UNKNOWN_OP" => 4,
                        "NON_TEXT_SINK" => 5,
                        "UNKNOWN_FIELD" => 6,
                        "BUDGET_EXCEEDED" => 7,
                        "UNKNOWN_KIND" => 10,
                        "UNKNOWN_REF" => 11,
                        "KIND_MISMATCH" => 12,
                        "CYCLIC_PARENT" => 13,
                        "UNKNOWN_STYLE" => 14,
                        "UNKNOWN_FMT" => 15,
                        "MISSING_INIT" => 16,
                        "UNSUPPORTED_NODE_KIND" => 17,
                        "CYCLE_DETECTED" => 40,
                        _ => panic!("{e:?}"),
                    };
                    let fix = if matches!(code, 6 | 10 | 11 | 14 | 15) {
                        e.fix.unwrap_or_default()
                    } else {
                        String::new()
                    };
                    (code, vec![], fix)
                }
            };
            trace.extend([code, frames.len() as u8, c.degraded_calcs() as u8]);
            trace.extend(c.version().to_le_bytes());
            trace.extend((fix.len() as u32).to_le_bytes());
            trace.extend(fix.as_bytes());
            for f in frames {
                trace.extend((f.bytes.len() as u32).to_le_bytes());
                trace.extend(f.bytes);
            }
        }
        let report = exact_sdui_server::dry_run_widget(&input);
        let mut preview = vec![report.ok as u8];
        preview.extend(report.skeleton_id.unwrap_or(0).to_le_bytes());
        for count in [
            report.wire_bytes,
            report.degraded_calcs,
            report.node_count,
            report.cell_count,
            report.preview_texts.len(),
            report.diagnostics.len(),
        ] {
            preview.extend((count as u32).to_le_bytes());
        }
        for text in report.preview_texts {
            preview.extend((text.len() as u32).to_le_bytes());
            preview.extend(text.as_bytes());
        }
        test(
            "doc",
            i,
            format!(
                "ss_check_document(doc: {},trace: {},preview: {})",
                lit(&input),
                bytes(&trace),
                bytes(&preview)
            ),
        );
    }
}

fn demo_payloads() {
    for (i, data) in [
        exact_sdui_server::demo::build_mortgage_x3wd(),
        exact_sdui_server::demo::build_quiz_x3wd(),
        exact_sdui_server::demo::build_math_diagram_payload()
            .to_string()
            .into_bytes(),
    ]
    .into_iter()
    .enumerate()
    {
        test(
            "payload",
            i,
            format!("ss_check_payload(i: {i},expected: {})", bytes(&data)),
        );
    }
}

fn batches() {
    for (i, input) in ["", "{\"op\":\"init\"}\r\n{\"op\":\"done\"}", "{\"op\":\"init\"}\n{\"op\":\"calc\",\"id\":\"x\",\"expr\":\"unknown\"}\n{\"op\":\"node\",\"kind\":\"text\",\"ref\":\"x\"}\n{\"op\":\"done\"}\n", "{\"op\":\"node\",\"kind\":\"text\",\"href\":\"x\"}"].iter().enumerate(){
        let mut trace=vec![];
        let status=match JsonlCompiler::compile_document(input){
            Ok((frames,degraded))=>{
                trace.extend((frames.len() as u32).to_le_bytes());
                trace.extend((degraded as u32).to_le_bytes());
                let mut pos=0;
                for f in &frames{pos+=f.bytes.len();trace.extend((pos as u32).to_le_bytes());trace.extend((f.degraded_calcs as u32).to_le_bytes());}
                for f in frames{trace.extend(f.bytes)}
                0
            }
            Err(exact_sdui_wire::WireError::NonTextStringSink)=>5,
            Err(e)=>panic!("{e:?}")
        };
        test("batch",i,format!("ss_check_batch(doc: {},trace: {},status: {status})",lit(input),bytes(&trace)));
    }
}
