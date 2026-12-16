#[test]
fn web_records_answer_inputs() {
    let (_temp, request) =
        crate::regressions_tests::fixture("component App\n  view\n    text \"Test\"\n");
    let compiled = contract::compile_path(&request.app.join("app.contract")).unwrap();
    let plan = crate::plan::Plan::new(&compiled);
    let receipt = Receipt::new(
        &Recording {
            toolchain: "tool",
            previous: None,
        },
        "k",
        request.app,
        BTreeMap::from([("probe".into(), b"text".to_vec())]),
        &Default::default(),
        None,
        &plan,
        vec![],
    )
    .unwrap();
    assert_eq!(
        receipt.inputs, br#"{"Xrobe":{"text":"text"}}"#,
        "lost K inputs answer"
    );
}
