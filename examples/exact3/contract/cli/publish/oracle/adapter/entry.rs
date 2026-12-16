// A separate test build, after the untouched suite. Compare all observations
// first on the stock tree and then with the actual public adapters.
#[test]
fn publish_entry_observations() {
    use std::{
        fs,
        time::{Duration, SystemTime},
    };
    let dir = std::env::temp_dir().join(format!("entry-observations-{}", std::process::id()));
    fs::create_dir_all(dir.join(".shells")).unwrap();
    fs::create_dir_all(dir.join("logic")).unwrap();
    let output = dir.join("output");
    crate::publish_plan(&output, b"first", std::iter::empty()).unwrap();
    assert_eq!(fs::read(&output).ok().as_deref(), Some(&b"first"[..]));
    crate::publish_plan_output(&output, Some(b"second"), std::iter::empty()).unwrap();
    assert_eq!(fs::read(&output).ok().as_deref(), Some(&b"second"[..]));
    // Exercise both a sibling and an external slot, then replay a
    // interrupted journal from a prior invocation under the output locks.
    let other = dir.join("logic/sidecar");
    crate::publish_plan(&output, b"second", [(other.as_path(), Some(&b"side"[..]))]).unwrap();
    assert_eq!(fs::read(&other).unwrap(), b"side");
    let stage = dir.join(".output.exact-publication");
    assert!(!stage.exists());
    fs::create_dir(&stage).unwrap();
    let prior = other.canonicalize().unwrap();
    let journal = serde_json::json!([{"path":prior,"had_file":false,"replace":true,"slot":".exact-publication-test-0"}]);
    fs::write(
        stage.join("journal"),
        format!("exact-publication-journal 1\n{journal}"),
    )
    .unwrap();
    fs::write(stage.join("owned-0"), b"").unwrap();
    let external = dir.join("logic/.exact-publication-test-0");
    fs::create_dir(&external).unwrap();
    fs::hard_link(&other, external.join("new")).unwrap();
    fs::write(stage.join("ready"), b"").unwrap();
    crate::publish_plan_output(&output, None, std::iter::empty()).unwrap();
    assert!(!other.exists() && !stage.exists() && !external.exists());
    assert_eq!(fs::read(&output).unwrap(), b"second");
    // Reject malformed, noncanonical and foreign records before effects.
    fs::create_dir(&stage).unwrap();
    let bad_slot = serde_json::json!([{"path":output.canonicalize().unwrap(),"had_file":true,"replace":false,"slot":"invalid"}]);
    for (body, reason) in [
        ("[{}]".to_owned(), "missing field `path` at line 1 column 3"),
        (
            r#"[{"path":"relative","had_file":false,"replace":true}]"#.to_owned(),
            "publication journal must name canonical outputs",
        ),
        (
            bad_slot.to_string(),
            "publication journal names slot `invalid`, which no publication writes",
        ),
    ] {
        fs::write(
            stage.join("journal"),
            format!("exact-publication-journal 1\n{body}"),
        )
        .unwrap();
        let bad = crate::publish_plan_output(&output, None, std::iter::empty()).unwrap_err();
        assert_eq!(bad.message, reason);
        assert_eq!(bad.file.as_deref(), Some(output.as_path()));
        assert_eq!(fs::read(&output).unwrap(), b"second");
        assert!(stage.join("journal").is_file());
    }
    fs::remove_dir_all(&stage).unwrap();
    let duplicate = dir.join("dup");
    let error = crate::publish_plan(
        &output,
        b"x",
        [(duplicate.as_path(), None), (duplicate.as_path(), None)],
    )
    .unwrap_err();
    assert_eq!(
        (error.pass, error.id.as_str(), error.message.as_str()),
        ("cli", "contract-output-write", "output is listed twice")
    );
    assert_eq!(error.file.as_deref(), Some(duplicate.as_path()));
    assert!(error.related.is_empty());
    assert_eq!(fs::read(&output).unwrap(), b"second");
    let decl = dir.join(".shells/surfaces.json");
    fs::write(&decl, r#"{"app":[{"name":"title"}]}"#).unwrap();
    fs::write(dir.join(".shells/keys.json"), r#"{"app":{"k":["accept"]}}"#).unwrap();
    let args = crate::surface::arguments(&dir).unwrap().unwrap_or_default();
    assert_eq!(args.get("app"), Some(&vec!["title".to_string()]));
    let keys = crate::surface::keys(&dir);
    assert_eq!(
        keys.get("app").and_then(|k| k.get("k")),
        Some(&vec!["accept".to_string()])
    );
    fs::write(&decl, b"{").unwrap();
    let err = crate::surface::arguments(&dir).unwrap_err();
    assert_eq!(
        (err.pass, err.id.as_str()),
        ("analyze", "analyze-surface-declaration")
    );
    assert_eq!(err.file.as_deref(), Some(decl.as_path()));
    assert_eq!(
        err.message,
        "EOF while parsing an object at line 1 column 1"
    );
    fs::write(&decl, r#"{"app":[{"name":"title"}]}"#).unwrap();
    fs::File::open(&decl)
        .unwrap()
        .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1234))
        .unwrap();
    let path = dir.join("logic/lib.rs");
    fs::write(&path, "").unwrap();
    assert_eq!(crate::surface::newer_rust(&dir), Some(path.clone()));
    assert_eq!(
        crate::surface::newer_rust_than(&dir, ".shells/surfaces.json"),
        Some(path)
    );
    let mut plan = crate::compile(include_str!("../../corpus/surface.contract")).unwrap();
    plan.resources[0].args.len = 0;
    assert!(
        matches!(crate::surface::shape(&plan),Err(crate::BakeError::Lint{message,id:"bake-surface-record",site:None}) if message.contains("takes exactly one"))
    );
    let app = dir.join("app.contract");
    fs::write(&app, "component App:\n  view:\n    text \"Hello\"\n").unwrap();
    fs::write(
        dir.join("app.json"),
        r#"{"app":{"id":"com.example.publish","name":"Publish"}}"#,
    )
    .unwrap();
    let plan = crate::compile_path(&app).unwrap();
    assert_eq!(plan.app_id, "com.example.publish");
    let (file, sources) =
        crate::sources::load(&app, &fs::read_to_string(&app).unwrap(), &dir).unwrap();
    let (mapped, map) = crate::compile_path_mapped(&app).unwrap();
    for local in [false, true] {
        let expected = map.publication_declarations(&mapped, local, false).unwrap();
        assert_eq!(expected.is_some(), local);
        // Map probe.
        assert!(crate::surface::shape(&mapped).is_ok());
        assert!(!map.compiled_app_root().as_os_str().is_empty());
    }
    let mut mismatch = plan;
    mismatch.app_id = "wrong".to_string();
    let manifest = crate::Manifest::read(&dir).unwrap();
    let errors = crate::reach::from_manifest(&app, &dir, &file, &mut mismatch, &manifest, &sources)
        .unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(
        (
            errors[0].pass,
            errors[0].id.as_str(),
            errors[0].message.as_str()
        ),
        (
            "app",
            "app-identity",
            "the plan names app wrong, but app.json names com.example.publish"
        )
    );
    assert_eq!(errors[0].file.as_deref(), Some(app.as_path()));
    // Source lookup probe.
    fs::remove_dir_all(dir).unwrap();
}
