// Exercise constructed Values independently of the app.json parser limit.
fn depth_cases(
    plan: &exact_plan::Plan,
    host: &rust::host_manifest::HostTemplate,
    other: &adapted::host_manifest::HostTemplate,
) -> usize {
    use serde_json::Value;
    let mut checks = 0;
    for depth in [125, 126, 127, 128, 129, 512] {
        let nested = || (0..depth).fold(json!(0), |v, _| Value::Array(vec![v]));
        for granted in [false, true] {
            let mut value = json!({"grants":[["clipboard.write"]], "extra":null});
            value["extra"] = nested();
            if granted {
                value["grants"] = json!(["clipboard.write"]);
            }
            assert_eq!(
                wire::value_bytes(&value),
                serde_json::to_vec(&value).unwrap()
            );
            let expected = rust::clipboard_writer(plan, &value);
            assert_eq!(
                adapted::clipboard_writer(plan, &value),
                expected,
                "clipboard depth {depth}"
            );
            assert_eq!(expected.is_ok(), granted);
            checks += 1;

            let mut m = contract::Manifest::default();
            m.json = json!({"link":[]});
            m.json["link"] = Value::Array(vec![
                nested(),
                if granted {
                    json!("sqlite")
                } else {
                    json!(["sqlite"])
                },
            ]);
            let reference = original::reasons(&m, host);
            assert_eq!(current::reasons(&m, other), reference, "link depth {depth}");
            let raw = wire::value_bytes(&m.json["link"]);
            let tag = ast::ast_key(0, b"link", &raw, false, false, false).unwrap();
            assert_eq!(tag, if granted { 6 } else { 7 });
            assert_eq!(reference.contains("sqlite_unlinked"), granted);
            checks += 1;
        }
    }
    checks
}

fn privacy_cases() -> Vec<serde_json::Value> {
    use std::time::Instant;
    let mut timings = vec![];
    for size in [200, 400, 800, 1600, 3200] {
        let api: Vec<_> = (0..size)
            .rev()
            .map(|i| rust::host_manifest::RequiredPrivacyApi {
                category: format!("category-{i:05}"),
                reasons: vec!["reason".into()],
            })
            .collect();
        let other: Vec<_> = api
            .iter()
            .map(|a| adapted::host_manifest::RequiredPrivacyApi {
                category: a.category.clone(),
                reasons: a.reasons.clone(),
            })
            .collect();
        let start = Instant::now();
        let expected = rust::plist::render_privacy_manifest(&[], &api);
        let rust_ns = start.elapsed().as_nanos() as u64;
        let start = Instant::now();
        let actual = adapted::plist::render_privacy_manifest(&[], &other);
        let adapted_ns = start.elapsed().as_nanos() as u64;
        assert_eq!(actual.as_bytes(), expected.as_bytes(), "{size} categories");
        timings.push(json!({"categories":size,"bytes":expected.len(),"rust_ns":rust_ns,"adapted_ns":adapted_ns}));
    }
    timings
}
