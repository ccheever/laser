// Added after all stock tests. The same source and scope were compiled
// through the pinned Rust lowerer to obtain the property rows and JSON.
#[test]
fn lower_adapter_decorations_probe() {
    let source = r#"decoration mark color="red" text-decoration="underline"
component App:
  view:
    textarea aria-label="Comment" decorations=TextDecorations(value="abc", spans=[])
"#;
    let mut file = contract_syntax::parse(source).unwrap();
    file.decoration_scopes
        .insert(0, vec![("alias".to_owned(), "mark".to_owned())]);
    let checked = contract_types::check(&file, crate::tags::style).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    let plan = crate::lower(&checked, &analysis, None).unwrap();
    let rows: Vec<_> = plan
        .bindings
        .iter()
        .filter(|b| b.kind == exact_plan::BindingKind::Prop && (b.id == 277 || b.id == 278))
        .map(|b| (b.id, b.written))
        .collect();
    assert_eq!(rows, [(277, true), (278, false)]);
    let expected = r#"{"alias":[[75,"red"],[71,"underline"]]}"#;
    assert!(plan.strings.iter().any(|entry| entry == expected));
}
