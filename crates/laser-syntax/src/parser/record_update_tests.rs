use super::syntax_tests::roundtrip;
use super::*;

#[test]
fn updates_roundtrip_in_every_expression_position() {
    for source in [
        "const X = { ..base, a: 1, b: 2 }",
        "const X = { ..base, n }",
        "const X = { ..base }",
        "const X = {\n..base\n}",
        "const X = { ..base, }",
        "const X = {\n..base,\na: 1\nb: 2\n}",
        "const X = { ..{ ..base, n: 1 }, n: 2 }",
        "const X = { ..base, inner: { ..base.inner, x: 2 } }",
        "const X = { ..base, inner: Inner { x: 2 } }",
        "const X = { ..Base { inner: Inner { x: 1 } }, n: 2 }",
        "fn f() { { ..base, n: 1 } }",
        "fn f() { let x = f({ ..base, n: 1 })\nreturn { ..x, n: 2 } }",
        "const X = [{ ..base, n: 1 }, { ..base, n: 2 }]",
        "const X = `updated ${ { ..base, n: 1 } }`",
        "fn f() { if ({ ..base, n: 1 }.ok) {} }",
        "fn f() { while ({ ..base, n: 1 }.ok) {} }",
        "fn f() { match ({ ..base, n: 1 }) { _ => { ..base, n: 2 } } }",
        "const X = { ..base, n: 1 }.n + 2",
        "const X = { ..if true { a } else { b }, n: 1 }",
    ] {
        roundtrip(source);
    }
}

#[test]
fn update_shape_printing_and_node_ids() {
    let source = "const X = { ..base, a: 1, b: { ..base.b, n } }";
    let mut d = Diagnostics::new();
    let (mut file, next) = parse_file(FileId(0), source, 100, &mut d);
    assert!(!d.has_errors(), "{d:?}");
    assert_eq!(crate::print_file(&file), format!("{source}\n"));
    let ItemKind::Const(c) = &file.items[0].kind else {
        panic!()
    };
    let ExprKind::RecordUpdate { base, fields } = &c.value.kind else {
        panic!()
    };
    assert!(matches!(base.kind, ExprKind::Path(_)));
    assert_eq!(fields.len(), 2);
    let ExprKind::RecordUpdate { fields, .. } = &fields[1].value.as_ref().unwrap().kind else {
        panic!()
    };
    assert_eq!(fields[0].name.name, "n");
    assert!(fields[0].value.is_none());
    let mut ids = vec![];
    nodes::file(&mut file, &mut |id| ids.push(id.0));
    assert_eq!(ids, (100..next).collect::<Vec<_>>());
}

#[test]
fn conditions_require_parentheses_and_recover_at_next_item() {
    for source in [
        "fn bad() { if { ..base, ok: true } {} }",
        "fn bad() { while { ..base, ok: true }.ok {} }",
        "fn bad() { match { ..base } { _ => 1 } }",
    ] {
        let mut d = Diagnostics::new();
        let (file, _) = parse_file(FileId(0), &format!("{source}\nfn good() {{}}"), 0, &mut d);
        assert_eq!(d.error_count(), 1, "{d:?}");
        assert_eq!(d.items[0].code, "E_UNEXPECTED_TOKEN");
        assert!(d.items[0].message.contains("parentheses"));
        assert_eq!(file.items[0].name().unwrap().name, "good");
    }
}
