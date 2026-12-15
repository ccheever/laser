// Additional public-API probes. Run in separate libtest processes on the
// reference and the overlay. Do not count these as original server tests.
use exact_sdui_server::*;
use exact_sdui_wire::math_layout::MathLayout;
use std::collections::BTreeMap;

fn context<'a>(cells: &'a BTreeMap<String, u16>) -> ParseCtx<'a> {
    ParseCtx {
        cells,
        calcs: cells,
        loop_var: None,
        tables: &[],
    }
}

#[test]
fn formula() {
    let cells = BTreeMap::from([("x".to_owned(), 0), ("y".to_owned(), 7)]);
    for s in ["x == y < 1", "1E5", "x +"] {
        println!("PROBE {:?}", parse_formula(s, &context(&cells)));
    }
}

#[test]
fn interpolation() {
    let cells = BTreeMap::from([("x".to_owned(), 0)]);
    for s in ["a{x + 1}", "{x"] {
        println!("PROBE {:?}", expr_parser::parse_interp(s, &context(&cells)));
    }
}

#[test]
fn public_results() {
    use exact_sdui_wire::ScalarValue;
    let mut template = ScreenTemplate::new("s", "", 1);
    template.column(StyleSpec::default(), |col| {
        col.slot_text("z", StyleSpec::default(), "first");
        col.slot_text("a", StyleSpec::default(), "last");
    });
    let mut screen = template.compile(1).unwrap();
    let old = screen.slots.remove("z").unwrap();
    screen.slots.insert("y".into(), old);
    let mut session = ScreenSession::new(screen);
    println!(
        "PROBE {:?}",
        session.diff(&[("y", ScalarValue::Str("first".into()))])
    );
    for n in [
        0.0,
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
    ] {
        println!(
            "PROBE {:?}",
            session.diff(&[
                ("a", ScalarValue::Number(n)),
                ("y", ScalarValue::Number(-n))
            ])
        );
    }
    println!("PROBE {:?}", session.checkpoint_deltas());
    println!("PROBE {:?}", demo::demo_manifest());
    println!("PROBE {:?}", demo::demo_screen_slot_updates("study", 1, 2));
    println!("PROBE {:?}", demo::build_pendulum_artifact_html());
    let mut spec = DiagramSpec {
        kind: DiagramKind::from_name("flow").unwrap(),
        nodes: vec![DiagramNode {
            id: "x".into(),
            label: "π".into(),
        }],
        edges: vec![],
    };
    println!(
        "PROBE {:?}",
        layout_diagram(&spec).unwrap().encode_labels_wire()
    );
    spec.nodes[0].id.clear();
    println!("PROBE {:?}", layout_diagram(&spec).err());
    let layout = MathLayout {
        width: 100001.,
        height: 10.,
        baseline: 0.,
        runs: vec![],
        rules: vec![],
    };
    println!("PROBE {:?}", lower_math_rules_to_vector(&layout));
    println!(
        "PROBE {:?}",
        validate_first_party_url("http://[::0:0:0:0:0:0:0:1]/", true)
    );
    println!(
        "PROBE {:?}",
        PushHub::with_epoch(17).update_session("missing", &[])
    );
    println!("PROBE {:?}", diagnostics::allowed_fields_for_op("cell"));
    println!("PROBE {:?}", diagnostics::suggest_field("cell", "vale"));
    println!("PROBE {:?}", is_within_one_edit("a", "ab"));
    println!(
        "PROBE {}",
        JsonlDiagnostic::new(2, "calc", "expr", "x", "why", Some("retry".into()))
    );
    for s in ["{", "truX", r#""\u+000""#] {
        println!(
            "PROBE {:?}",
            JsonlCompiler::new().feed_line_checked(s).err()
        );
    }
    println!(
        "PROBE {:?}",
        JsonlCompiler::new().feed_line_checked(r#"{"op":"patch","cells":{"x":1}}"#)
    );
    for raw in [
        r#"{"op":"patch","nodes":{"α":{"style":{"tone":"mutd"}}}}"#,
        r#"{"op":"patch","calcs":{"dog":"2+"}}"#,
        r#"{"op":"patch","cells":{"car":5},"calcs":{"dog":"bad"}}"#,
        r#"{"op":"patch","cells":[]}"#,
        r#"{"op":"patch","calcs":0}"#,
        r#"{"op":"patch","nodes":false}"#,
        r#"{"op":"patch","cells":{"cat":1}}"#,
        r#"{"op":"patch","calcs":{"do":1}}"#,
        r#"{"op":"patch","nodes":{"αβ":{}}}"#,
        r#"{"op":"patch","cells":{"car":false}}"#,
        r#"{"op":"patch","calcs":{"dog":1}}"#,
        r#"{"op":"patch","nodes":{"α":"bad"}}"#,
        r#"{"op":"patch","nodes":{"α":{"tetx":"hi"}}}"#,
    ] {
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
        println!(
            "PROBE {:?} {} {}",
            c.feed_line_checked(raw).err(),
            c.version(),
            c.line_no()
        );
        println!(
            "PROBE {:?}",
            c.feed_line_checked(r#"{"op":"patch","cells":{"car":3}}"#)
        );
    }
    println!("PROBE {:?}", diagnostics::allowed_fields_for_op("cell"));
    println!(
        "PROBE {:?}",
        validate_first_party_url("http://[::0:0:0:0:0:0:0:1]/", true)
    );
    let mixed = [
        r#"{"op":"patch","cells":{"cat":1}}"#,
        "",
        r#"{"op":"node","kind":"text","fmt":"bad"}"#,
        "{",
        r#"{"op":"done"}"#,
    ]
    .join("\r\n");
    println!("PROBE {:?}", dry_run_widget(&mixed).diagnostics);
    for raw in [
        r#"{"op":"node","kind":"text","style":{"surfac":"card"}}"#,
        r#"{"op":"node","kind":"text","style":{"tone":0}}"#,
        r#"{"op":"node","kind":"text","style":{"surface":"crd"}}"#,
    ] {
        println!(
            "PROBE {:?}",
            JsonlCompiler::new().feed_line_checked(raw).unwrap_err()
        );
    }
    for raw in [
        r#"{"op":"series","id":"s","from":"cat","to":1,"x":2,"y":3}"#,
        r#"{"op":"series","id":"s","from":1,"to":2,"x":"bad","y":3}"#,
    ] {
        let mut c = JsonlCompiler::new();
        c.feed_line_checked(r#"{"op":"cell","id":"car","value":2}"#)
            .unwrap();
        println!("PROBE {:?}", c.feed_line_checked(raw).unwrap_err());
    }
    for n in [512, 513, 600] {
        let doc = [
            r#"{"op":"init","id":"ovf","title":"Ovf"}"#.to_owned(),
            format!(
                r#"{{"op":"cell","id":"s","kind":"string","value":"{}"}}"#,
                "a".repeat(n)
            ),
            r#"{"op":"node","id":"t","parent":"root","kind":"text","text":"{s}{s}"}"#.to_owned(),
            r#"{"op":"done"}"#.to_owned(),
        ]
        .join("\n");
        println!("PROBE {:?}", dry_run_widget(&doc).diagnostics);
    }
    for style in [
        StyleSpec {
            emphasis: Some("captio".into()),
            ..StyleSpec::default()
        },
        StyleSpec {
            padding: Some("captio".into()),
            ..StyleSpec::default()
        },
    ] {
        println!("PROBE {}", style.to_preset().unwrap_err());
    }
    let bad = StyleSpec {
        surface: Some("bogus".into()),
        ..StyleSpec::default()
    };
    println!("PROBE {}", bad.to_preset().unwrap_err());
    let style = StyleSpec::default().to_preset().unwrap();
    println!("PROBE {:?}", StyleSpec::from(style));
}
