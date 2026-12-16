// Run separately from the unmodified Cargo suites. The staging driver
// appends the original bundled_family function as reference_family.
#[test]
fn component_family_differential() {
    let tokens = BTreeMap::from([
        ("body".to_owned(), vec!["sans-serif".to_owned(), "BUNDLED, serif".to_owned()]),
        ("fallback".to_owned(), vec!["Unknown, serif".to_owned()]),
    ]);
    let prefix = "font \"Bundled\"\n  400 = \"assets/fixture.ttf\"\nstyle Ink\n  font-family=\" body \"\nstyle Plain\n  font-family=\"fallback\"\n";
    for (fields, expected) in [
        ("", false),
        ("class=Ink", true),
        ("class=Plain", false),
        ("class=Missing", true),
        ("font-family=\"bUnDlEd\"", true),
        ("font-family=\"unknown\"", false),
        ("font-family=\" body \"", true),
        ("class=Ink font-family=\"fallback\"", false),
        ("class=Missing font-family=\"unknown\"", false),
        ("class=Plain font-family=\"Bundled\"", true),
    ] {
        let source = format!("{prefix}component App\n  view\n    text \"A\" {fields}\n");
        let file = contract_syntax::parse(&source).unwrap();
        let Node::Element { attrs, .. } = &file.components[0].view[0] else {
            panic!("expected the parsed text element");
        };
        let original = reference_family(&file, &tokens, attrs);
        assert_eq!(original, expected, "{fields}");
        assert_eq!(bundled_family(&file, &tokens, attrs), original, "{fields}");
    }
}
