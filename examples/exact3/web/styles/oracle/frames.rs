#[test]
fn harvest_styles_vectors_frames() {
    use exact_plan::{BindingsRange, BindingsRow, Code, KeyframesRow, NodesRow, StrId};
    use std::fmt::Write;
    fn put(dst: &mut Vec<u8>, s: &str) {
        dst.extend((s.len() as u32).to_le_bytes());
        dst.extend(s.as_bytes());
    }
    let mut cases = String::new();
    for (index, text) in [
        "",
        "none",
        "probe 1s linear paused",
        "1s probe, glide 20ms",
        "probe 1s, probe 2s",
        "other 1s",
        "1s steps(2) glide",
        "1s cubic-bezier(0,0,1,1) probe",
        "'glide' 1s",
        "garbage ???",
        "oops,",
        "probe -1s",
        "probe",
        "glide",
        "probe 1s linear(0, 0.5, 1)",
        "bad 1s",
        "skip",
        "choice",
        "dynamic",
        "empty",
    ]
    .iter()
    .enumerate()
    {
        let mut p = exact_plan::Plan::default();
        let mut rules = Vec::new();
        if *text != "empty" {
            for (i, s) in [
                "glide",
                "probe",
                "5x",
                "-7",
                "--8",
                "-",
                "a! b",
                "Σ雪",
                "\0\n\x1f\u{7f}",
                "other",
                "probe",
            ]
            .iter()
            .enumerate()
            {
                p.strings.push(*s);
                let body = format!("to{{opacity:{i}}}");
                p.strings.push(&body);
                p.keyframes.push(KeyframesRow {
                    name: StrId(i as u32 * 2),
                    css: StrId(i as u32 * 2 + 1),
                });
                put(&mut rules, s);
                put(&mut rules, &body);
            }
        }
        let mut expression = Vec::new();
        let mut code = vec![2];
        code.extend((p.strings.len() as u32).to_le_bytes());
        p.strings.push(*text);
        code.push(40);
        let mut id = StyleId::Animation as u16;
        if *text == "skip" {
            id = 0;
        } else if *text == "dynamic" {
            code = vec![4, 40];
            expression.push(0)
        } else if *text == "choice" {
            code = vec![
                1, 1, 30, 17, 0, 0, 0, 2, 2, 0, 0, 0, 29, 22, 0, 0, 0, 2, 0, 0, 0, 0, 40,
            ];
            expression.extend([6, 0, 1]);
            put(&mut expression, "probe");
            expression.push(1);
            put(&mut expression, "glide");
        } else {
            expression.push(1);
            put(&mut expression, text);
        }
        let expr = Code {
            offset: 0,
            len: code.len() as u32,
        };
        p.code = code.into();
        p.bindings.to_mut().push(BindingsRow {
            kind: BindingKind::Style,
            id,
            expr,
            written: true,
        });
        let bindings = BindingsRange { start: 0, len: 1 };
        p.nodes.to_mut().push(NodesRow {
            node_type: 0,
            parent: None,
            arm: None,
            order: 0,
            handlers: Default::default(),
            bindings,
            surface: None,
        });
        let plan = Plan::new(&p);
        let result = stylesheet(&plan);
        writeln!(
            cases,
            "{}",
            serde_json::json!([index, expression, rules, result])
        )
        .unwrap();
    }
    std::fs::write(std::env::var("STYLE_FRAMES").unwrap(), cases).unwrap();
}
