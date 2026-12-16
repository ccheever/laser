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
    // One byte past a 2^28-byte window: at_digest_step hashes the window.
    // The digest of 268435457 zero bytes is from `head -c 268435457
    // /dev/zero | shasum -a 256`.
    let sparse = tool::root().join("target/diagnostic-probe-sparse");
    std::fs::File::create(&sparse).unwrap().set_len((1 << 28) + 1).unwrap();
    let big = tool::artifact(&sparse);
    std::fs::remove_file(&sparse).unwrap();
    let big = big.unwrap();
    assert_eq!(big.bytes, (1 << 28) + 1);
    assert_eq!(big.revision, "sha256:da6ce8755151acd05195db67ebce3ee0fb5f4012e71e821cc5750f3304eaf41e");
    let root = tool::root();
    let alternate = root
        .parent()
        .unwrap()
        .join(".")
        .join(root.file_name().unwrap())
        .join("Cargo.toml");
    assert_eq!(tool::artifact(&alternate).unwrap(), file);
    // Replay the dispatch inputs even where Windows-only build effects are unavailable.
    for (target, expected) in [
        ("host", serde_json::json!(["prebuild_host"])),
        ("device", serde_json::json!(["prebuild", 0])),
        ("simulator", serde_json::json!(["prebuild", 1])),
    ] {
        let actual: serde_json::Value =
            serde_json::Value::Array(tool::diag_cli(30, &["prebuild".into(), target.into()]));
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
        tool::diag_qualification(br#"{"findings":[{}]}"#, None)
            .unwrap_err()
            .to_string(),
        "missing field `id`"
    );
    let frame = tool::diag_qualification(br#"{"findings":[],"result":"ok"}"#, None).unwrap();
    assert_eq!(frame[3], "ok");
    // A document whose canonical form outgrows the input (each 1e9 becomes
    // a longer number) makes the decoder grow its scratch (at_decode_grow).
    let grown = format!(r#"{{"findings":[],"result":[{}]}}"#, vec!["1e9"; 64].join(","));
    let grown = tool::diag_qualification(grown.as_bytes(), None).unwrap();
    assert_eq!(grown[3].as_array().unwrap().len(), 64);
    assert_eq!(grown[3][0].as_f64(), Some(1e9));
    let rich = include_str!("diagnostic_valid.json");
    let doc = tool::diag_qualification(rich.as_bytes(), None).unwrap();
    let findings: Vec<exact_diag::Diagnostic> = serde_json::from_value(doc[5].clone()).unwrap();
    let mut o =
        exact_op::Outcome::new(serde_json::json!([i64::MIN, u64::MAX, 1.5, -0.0]), "tested");
    o.findings = findings.clone();
    let e = tool::envelope_of("test", vec![], std::time::Instant::now(), Ok(o.clone()));
    assert_eq!(e.findings, findings);
    assert_eq!(e.result, o.result);
    let (bytes, _) = tool::diag_envelope("test", vec![], std::time::Instant::now(), Ok(o));
    let mut projected: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    projected["receipt"]["elapsed_ms"] = serde_json::Value::from(e.receipt.elapsed_ms);
    assert_eq!(projected, serde_json::to_value(&e).unwrap());
    // A reaped child is stopped; PID 1 refuses this user's signal zero
    // (the probe runs with DIAG_PROBE_ONLY, so no TERM is sent).
    let mut child = std::process::Command::new("/usr/bin/true").spawn().unwrap();
    let pid = child.id() as i32;
    child.wait().unwrap();
    tool::terminate(pid).unwrap();
    assert!(matches!(tool::terminate(1), Err(Failure::Internal(_))));
    assert_eq!(
        tool::run("/bin/sh", &["-c".into(), "printf ' \\342\\202 x\\n'".into()]).unwrap(),
        "\u{fffd} x"
    );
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
