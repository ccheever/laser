// Run this test-only caller against both implementations. Keep all
// nondeterministic identifiers until after the read-back and comparisons.
use super::*;
use serde_json::{json, Value};

pub(crate) fn trace() {
    let (_temp, request) =
        crate::regressions_tests::fixture("component App\n  view\n    text \"Hello\"\n");
    let compiled = contract::compile_path(&request.app.join("app.contract")).unwrap();
    let plan = crate::plan::Plan::new(&compiled);
    let out = &request.out;
    let app = request.app.canonicalize().unwrap();
    let make = |previous: Option<&Path>, key: &str, text: &str| {
        Receipt::new(
            &Recording {
                toolchain: "tool",
                previous,
            },
            key,
            app.clone(),
            BTreeMap::from([
                ("z".into(), vec![255]),
                ("a".into(), text.as_bytes().to_vec()),
            ]),
            &Default::default(),
            None,
            &plan,
            vec![],
        )
        .unwrap()
    };
    let mut cases = Vec::<Value>::new();
    cases.push(json!(why(out, None, "tool").unwrap_err()));
    fs::create_dir(out).unwrap();
    cases.push(json!(why(out, None, "tool").unwrap_err()));
    cases.push(json!(make(None, "a", "old")
        .stage(Path::new("/"), out)
        .unwrap_err()));
    let first = make(None, "one", "old").stage(out, out).unwrap();
    let bytes = fs::read(&first).unwrap();
    let mut v: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(v["app"], json!(app));
    assert_eq!(v["directory"], json!(directory(out).unwrap()));
    assert_eq!(v["build"]["target"], json!(out.canonicalize().unwrap()));
    assert!(v["build"]["steps"][0]["elapsed_ms"].is_u64());
    v["app"] = json!("app");
    v["directory"] = json!([0, 1, 2, 3]);
    v["build"]["target"] = json!("out");
    v["build"]["steps"][0]["elapsed_ms"] = json!(0);
    cases.push(v);
    cases.push(json!(why(
        out,
        Some(Path::new("web-records-no-app")),
        "other"
    )
    .unwrap_err()));
    cases.push(json!(why(
        out,
        Some(Path::new("web-records-no-app")),
        "tool"
    )
    .unwrap_err()));
    cases.push(json!(why(out, Some(out), "tool").unwrap_err()));
    let mut result = why(out, Some(&app), "tool").unwrap();
    result.target = "out".into();
    result.steps[0].elapsed_ms = Some(0);
    cases.push(json!(result));
    cases.push(json!(make(None, "a", "old").stage(out, out).unwrap_err()));
    assert_eq!(bytes, fs::read(&first).unwrap());
    let second = make(Some(out), "two", "new");
    drop(first);
    let second_file = second.stage(out, out).unwrap();
    let mut after = why(out, None, "tool").unwrap();
    after.target = "out".into();
    after.steps[0].elapsed_ms = Some(0);
    cases.push(json!(after));
    drop(second_file);
    cases.push(json!(why(out, None, "tool").unwrap_err()));
    fs::write(
        std::env::var("WEB_STAGE_TRACE").unwrap(),
        serde_json::to_vec(&cases).unwrap(),
    )
    .unwrap();
}
