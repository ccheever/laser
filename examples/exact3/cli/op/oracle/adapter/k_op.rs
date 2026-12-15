use exact_op::*;
#[test]
fn governs_handler_round_trip() {
    let req = Request {
        verb: "governs",
        host: None,
        target: None,
        flags: [("x", true)].into(),
        args: [
            ("arg", Some(Arg::Integer(-3))),
            ("f", Some(Arg::Path("foo".into()))),
            ("s", Some(Arg::String("y".into()))),
        ]
        .into(),
        cwd: std::env::temp_dir(),
        argv: vec!["exact".into(), "governs".into()],
    };
    assert!(req.flag("x"));
    assert_eq!(req.arg("arg"), Some(&Arg::Integer(-3)));
    assert_eq!(req.integer("arg"), Some(-3));
    assert_eq!(req.path("f"), Some(req.cwd.join("foo")));
    assert_eq!(req.string("s"), Some("y"));
    let handler: Handler = exact_governs::cli::run;
    let o = handler(&req);
    assert_eq!(o.findings.len(), 1);
    let e = Envelope::new(
        Some(req.verb),
        o,
        Receipt {
            tool: "exact".into(),
            version: "1".into(),
            argv: req.argv.clone(),
            input: req.input(),
            elapsed_ms: 3,
        },
        false,
    );
    assert_eq!(e.envelope, ENVELOPE_VERSION);
    assert_eq!(e.exit_code, e.verdict.exit_code());
    assert_eq!(e.next[0].argv[1], "explain");
    let json = serde_json::to_value(&e).unwrap();
    assert_eq!(json["verdict"], e.verdict.word());
    assert_eq!(json["receipt"]["input"]["args"]["arg"], -3);
    assert!(json.get("text").is_none());
    let tree = e.findings[0].clone().consequence(e.findings[0].clone());
    assert_eq!(
        every(&tree).collect::<Vec<_>>(),
        [&tree, &tree.consequences[0]]
    );
}
