// Extra adapter probe, compiled only after the stock suites finish.
#[test]
fn lower_adapter_spelling_probe() {
    assert_eq!(crate::tags::similar_tag("buton").as_deref(), Some("button"));
    assert_eq!(
        crate::tags::similar_attr("widt", true).as_deref(),
        Some("width")
    );
    assert_eq!(crate::tags::similar_attr("alertPar", false), None);
}
