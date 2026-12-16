// Scope this test to the broad link. A one-sheet pair succeeds in Rust.
// A changed successful wire result must reach the real Shape method.
#[test]
fn audit_pair_wire() {
    let mut census = crate::census::Census::design();
    census.edit_sheets.insert("index".into(), "a{}".into());
    let shape = take_shape(&mut census);
    let result = shape.pair_color("dark");
    if std::env::var_os("DESIGN_CORRUPT").is_some() {
        assert_eq!(result.err().as_deref(),
            Some("The paired colour changes the scheme across documents; author it in Forma and reopen the page"),
            "pair_color discarded the challenged token decision");
    } else {
        assert!(result.unwrap().is_some());
    }
}
