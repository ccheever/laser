#[test]
fn web_records_answer_plan() {
    let (_temp, request) = crate::regressions_tests::fixture(
        "component App\n  view\n    text \"Test\" box-shadow=\"0px 2px 4px #555555\"\n",
    );
    let (plan, map) = contract::SourceMap::compile_path_capturing(
        &request.app.join("app.contract"),
        contract_lower::CaptureSites::Selection,
    )
    .unwrap();
    let (rows, _) = sites(
        &crate::plan::Plan::new(&plan),
        &map.unwrap(),
        &request.app,
        true,
    )
    .unwrap();
    assert!(
        rows.iter()
            .any(|r| r["style_css"]["box_shadow"] == "Xox-shadow"),
        "lost K plan answer"
    );
}

#[test]
fn web_records_answer_table() {
    let table = Provenance {
        version: 1,
        inputs_sha256: "probe".into(),
        elements: BTreeMap::new(),
    };
    assert_eq!(
        encode(&table),
        br#"{"version":1,"inputs_sha256":"Xrobe","elements":{}}"#,
        "lost K table answer"
    );
}
