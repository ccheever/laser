fn live_collection() {
    let source = r#"fn double(x: number) -> number = x + x
component App:
  view:
    list virtualized=true height=384 estimated-item-height=48 keep-mounted=[1, 2]:
      for n in range(10) key=n:
        text "Row" height=20 margin-top=`${double(2)}px`
"#;
    let file = contract_syntax::parse(source).unwrap();
    let checked = contract_types::check(&file, lower::tags::style).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    let plan = lower::lower(&checked, &analysis, None).unwrap();
    let binding = plan
        .nodes
        .iter()
        .flat_map(|node| node.bindings.iter())
        .map(|id| plan.binding(id))
        .find(|b| {
            b.kind == exact_plan::BindingKind::Prop
                && b.id == exact_kernel_style::PropId::KeepMounted as u16
        })
        .unwrap();
    assert!(binding.written);
    let at = binding.expr.offset as usize;
    let mut expect = exact_plan::asm::Asm::new();
    expect.number(1.0).number(2.0).list(2);
    assert_eq!(
        &plan.code[at..at + binding.expr.len as usize],
        expect.finish()
    );
}
