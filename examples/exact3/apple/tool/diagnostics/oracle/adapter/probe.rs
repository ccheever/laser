// On the unmodified binding every observation holds. Replacing any
// one entry by an early return must break one of these observations.
use exact_apple_tool::{self as tool, diag_k, Failure};
fn main() {
    let e = Failure::from("defect");
    assert_eq!(e.class(), exact_diag::Class::Internal);
    assert_eq!(e.to_string(), "defect");
    assert_eq!(
        tool::root(),
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap()
    );
    assert_eq!(
        tool::run("/bin/echo", &["hello".to_string()]).unwrap(),
        "hello"
    );
    assert_eq!(
        tool::swift_module_cache(std::path::Path::new("d")),
        std::path::Path::new("d/swift-cache")
    );
    let file = tool::artifact(&tool::root().join("Cargo.toml")).unwrap();
    assert_eq!(file.path, "Cargo.toml");
    assert!(file.revision.starts_with("sha256:"));
    // Replay the dispatch inputs even where Windows-only build effects are unavailable.
    for (target, expected) in [
        ("host", serde_json::json!(["prebuild_host"])),
        ("device", serde_json::json!(["prebuild", 0])),
        ("simulator", serde_json::json!(["prebuild", 1])),
    ] {
        let actual: serde_json::Value =
            tool::diag_call(30, serde_json::to_vec(&["prebuild", target]).unwrap());
        assert_eq!(actual, expected);
    }
    let args = vec![
        "build".into(),
        "simulator".into(),
        "--app".into(),
        "x".into(),
    ];
    let dispatch = tool::diag_cli(30, &args);
    assert_eq!(dispatch[0], "build_app");
    assert_eq!(dispatch[2], "x");
    let rejected = contract::compile("broken").unwrap_err();
    let expected = format!("app compilation refused: {rejected:?}");
    assert_eq!(Failure::Compile(Box::new(rejected)).to_string(), expected);
    let errors = Failure::finding("ink", &["cargo"]);
    assert_eq!(errors.to_string(), "ink");
    assert_eq!(errors.outcome_of(vec![]).findings[0].message, "ink");
    assert_eq!(
        tool::diag_qualification(br#"{"findings":[{}]}"#, None).unwrap_err().to_string(),
        "missing field `id`"
    );
    let frame = tool::diag_qualification(br#"{"findings":[],"result":"ok"}"#, None).unwrap();
    assert_eq!(frame[3], "ok");
    let mut job = [0; 17];
    assert_eq!(diag_k::at_qualification_step(&mut job, &[]).unwrap(), 0);
    assert_eq!(job[3], 4);
    assert_eq!(diag_k::at_limit(256, 20000).unwrap(), 10240);
    let e = tool::envelope_of(
        "build",
        vec!["tool".into()],
        std::time::Instant::now(),
        Err(Failure::environment("missing")),
    );
    assert_eq!(e.exit_code, 3);
    assert_eq!(e.findings[0].id, "apple.environment");
    assert_eq!(e.receipt.argv, ["tool"]);
}
