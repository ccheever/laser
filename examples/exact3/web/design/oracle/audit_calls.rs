// Supplemental scratch-only tests. No K calls here. Invoke the same
// Rust methods in stock and in all three links.
#[test]
fn audit_imports_and_checked_map() {
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().canonicalize().unwrap();
    let entry = app.join("app.contract");
    let extra = app.join("sibling.contract");
    let text = "component App\n  view\n    text \"Ready\"\n";
    std::fs::write(&entry, text).unwrap();
    std::fs::write(
        app.join("app.json"),
        include_str!("../tests/routes/history-app.json"),
    )
    .unwrap();
    std::fs::write(&extra, "saved").unwrap();
    let host = Design::read_session(
        app.clone(),
        text.into(),
        None,
        String::new(),
        BTreeMap::from([(extra.clone(), "saved".into())]),
    );
    assert_eq!(host.source_at(&entry), Some(text));
    assert_eq!(host.source_at(&extra), Some("saved"));
    assert_eq!(host.source_at(&app.join("unknown")), None);
    assert_eq!(
        host.source_overlays(),
        [
            (entry.clone(), text.into()),
            (extra.clone(), "saved".into())
        ]
    );
    host.check_imports().unwrap();
    std::fs::write(&extra, "changed").unwrap();
    assert_eq!(
        host.check_imports().unwrap_err(),
        "sibling.contract changed since the page was published; reopen it before editing"
    );
    let checked = exact_session_host::CompiledStyle::new(
        entry.clone(),
        contract::compile_path_source_mapped(&entry, text).unwrap(),
    );
    let err = host
        .prepare_checked_source_edit("other".into(), Some(&checked))
        .err()
        .unwrap();
    assert_eq!(
        err,
        "app.contract changed during preparation; reopen the page before editing"
    );
    assert_eq!(host.source(), text);
    assert_eq!(host.source_at(&extra), Some("saved"));
}

#[test]
fn audit_script_copy_and_verdict() {
    let mut installed = EditScripts::default();
    installed.route("path", ["one", "two", "", "", ""], Some(true));
    let mut same = installed.clone();
    same.route("path", ["one", "two", "", "", ""], Some(true));
    assert!(installed.matches(&same));
    same.route("path", ["one", "two", "", "", ""], Some(false));
    assert!(!installed.matches(&same));
    let mut next = installed.against();
    next.route("path", ["one", "two", "", "", ""], Some(true));
    let mut fork = next.clone();
    assert!(installed.matches(&fork));
    fork.route("path", ["", "changed", "", "", ""], Some(true));
    assert!(!installed.matches(&fork));
    assert_eq!(fork.work(), (1, 13, 0));
    assert_eq!(next.work(), (1, 6, 0));
    assert!(installed.matches(&next));
}

#[test]
fn audit_shape_pair_and_refusal() {
    let mut census = crate::census::Census::design();
    census.edit_sheets.insert("index".into(), "x".repeat(320));
    let shape = take_shape(&mut census);
    let paired = shape.pair_color("light").unwrap().unwrap();
    assert!(paired.pair_color("dark").unwrap().is_none());
    let mut census = crate::census::Census::design();
    let empty = take_shape(&mut census);
    assert_eq!(empty.pair_color("dark").err().unwrap(),
        "The paired colour changes the scheme across documents; author it in Forma and reopen the page");
}

#[test]
fn audit_literal_and_graph() {
    assert!(retained(true).starts_with("function retainedRegion(id,key,"));
    assert!(retained(false).starts_with("function(id,key,"));
    let design = "forma starter\n\ntheme\n  ui.tint = #123456\n";
    let parsed = exact_forma::parse(design).ok().unwrap();
    let name = &parsed.tokens.first().unwrap().name;
    assert_eq!(literal_token(design, name, "#654321"), Some(()));
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().canonicalize().unwrap();
    let entry = app.join("app.contract");
    let source = "component App\n  view\n    text \"Ready\"\n";
    std::fs::write(&entry, source).unwrap();
    std::fs::write(app.join("app.json"), include_str!("../tests/routes/history-app.json")).unwrap();
    let host = Design::read(&app).unwrap();
    assert_eq!(host.launch_copy().source(), source);
    assert_eq!(host.source_overlays(), [(entry, source.to_owned())]);
}
