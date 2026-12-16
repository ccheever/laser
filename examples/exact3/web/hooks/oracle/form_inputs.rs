// An additional scratch target. Include every original test unchanged.
// Use the pinned helpers to collect downstream inputs independently of
// the failing release-size assertion in the original hourly test.
include!("form.rs");

#[test]
fn downstream_form_inputs() {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    let mut pages = std::collections::BTreeMap::new();
    let mut publish = |name: &str, app: &Path, dev| {
        let html = published(app, &root.join(format!("out-{name}")), dev);
        assert!(pages.insert(name.to_owned(), html).is_none());
    };
    let boundary = derived_fixture(root, "boundary", include_str!("form-boundaries.contract"));
    for (mode, development) in [("release", false), ("development", true)] {
        publish(mode, &fixture(), development);
        publish(&format!("{mode}-boundary"), &boundary, development);
    }
    publish("items", &fixture().join("items"), false);
    let control = without_slice(FORM_SOURCE).replace(
        "\"Message accepted.\"",
        "\"Message accepted. const $slice=\".slice(0, 100)",
    );
    publish(
        "without-slice",
        &derived_fixture(root, "without-slice", &control),
        false,
    );
    let mut runner = boot(&fixture());
    for (name, values, enter) in [
        ("blank", ["", "", ""], false),
        ("malformed", ["Name", "name.example@test", "Message"], false),
        ("valid", ["Name", "name@test.example", "Message"], false),
        ("enter", ["Name", "name@test.example", "Message"], true),
        ("whitespace", ["  ", "name@test.example", "Message"], false),
    ] {
        for (id, value) in FIELDS.into_iter().zip(values) {
            runner
                .dispatch(node(&runner, id), Event::Input(value.into()))
                .unwrap();
        }
        let (id, event) = if enter {
            ("address", Event::Submit)
        } else {
            ("submit", Event::Press)
        };
        runner.dispatch(node(&runner, id), event).unwrap();
        let app = derived_fixture(root, name, &cold_source(&form_state(&runner)));
        publish(&format!("cold-{name}-release"), &app, false);
        publish(&format!("cold-{name}-development"), &app, true);
    }
    std::fs::write(
        std::env::var_os("HOOK_FORM_PAGES").unwrap(),
        serde_json::to_vec(&pages).unwrap(),
    )
    .unwrap();
    assert_eq!(pages.len(), 16);
    assert_eq!(
        inline_script(&pages["release"])
            .matches("const $slice=")
            .count(),
        1
    );
    assert!(inline_script(&pages["items"]).is_empty());
    assert!(pages["items"].contains(">Orders<") && pages["items"].contains(">Returns<"));
    let script = inline_script(&pages["without-slice"]);
    assert!(script.contains(".includes(") && script.contains("const $slice="));
    assert!(!script.contains("const $slice=(v,a,b)=>"));
}

// Keep this probe independent. A stale source prefix in the original
// retained_source helper must fail even if the other pages were built.
#[test]
fn downstream_form_retained() {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    for size in [8, 64] {
        let source = retained_source(size);
        for (style, body) in [("without", without_slice(&source)), ("with", source)] {
            let id = format!("{style}-{size}");
            published(&derived_fixture(root, &id, &body), &root.join(format!("out-{id}")), false);
        }
    }
}

// Independent inputs in the fixture's current grammar. The original
// retained_source probe above still runs, including its prefix assertion.
#[test]
fn downstream_form_current_grammar() {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    let mut pages = std::collections::BTreeMap::new();
    let rest = FORM_SOURCE.strip_prefix("component App:\n").unwrap();
    for size in [8, 64] {
        let mut source = format!(
            r#"component App:
  state retained = "Kept"
  action updateRetained:
    retained = "Changed"
{rest}
      button press=updateRetained:
        text "Update retained values"
"#
        );
        for id in 0..size {
            source.push_str(&format!("      text retained testId=\"retained-{id}\"\n"));
        }
        for (style, body) in [("without", without_slice(&source)), ("with", source)] {
            let name = format!("retained-{style}-{size}");
            let app = derived_fixture(root, &name, &body);
            let html = published(&app, &root.join(format!("out-{name}")), false);
            assert!(html.contains("Kept") && html.contains("Update retained values"));
            assert!(pages.insert(name,html).is_none());
        }
    }
    let output = std::path::PathBuf::from(std::env::var_os("HOOK_FORM_PAGES").unwrap());
    std::fs::write(output.with_extension("retained"),serde_json::to_vec(&pages).unwrap()).unwrap();
}
