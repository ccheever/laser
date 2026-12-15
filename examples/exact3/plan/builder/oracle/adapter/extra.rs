fn extra() {
    let empty = PlanBuilder::default();
    assert_eq!(empty.plan().encode(), Plan::default().encode());
    assert_eq!(empty.plan().stacks.len(), 0);
    let mut b = PlanBuilder::new(1, 2);
    let num = b.primitive(TypeKind::Number);
    let list = b.list(num);
    let cap = b.list_with_maximum(num, std::num::NonZeroU32::new(3));
    assert_ne!(list, cap);
    let opt = b.option(list);
    let record = b.record("R", &[("x", opt)]);
    b.string_enum(&["x".into(), "y".into()]);
    let mut asm = exact_plan::asm::Asm::new();
    asm.bool(true);
    let body = b.code(asm);
    assert_eq!(b.constant(&Value::Bool(true)), body);
    let initial = b.no_data();
    let value = b.data(&Value::Bool(true));
    assert_eq!(value.offset, initial.offset);
    b.query_param("q");
    let plan = b.finish().unwrap();
    let mut resumed = PlanBuilder::from_plan(plan);
    assert_eq!(resumed.option(list), opt);
    assert_eq!(resumed.str("R"), resumed.plan().types[record.0 as usize].name);
    resumed.theme_entry("one", "", "#003366");
    resumed.theme_token("two", "", "2", 2, &["2", "3"]);
    assert_eq!(resumed.plan().theme.len(), 2);
}
