#[test]
fn component_scope_differential() {
    use contract_syntax::{Action, Param, EXACT_RM_RESOURCE, EXACT_RM_SHAPE};
    use contract_types::{ComponentTypes, Ref, Ty, Types};
    let span = Span::point(3, 4);
    let param = |s: &str| Param {
        name: s.into(),
        ty: None,
        span,
    };
    let mut c = Component {
        name: "Panel".into(),
        props: vec![param("label")],
        injects: vec![param("context")],
        ..Default::default()
    };
    for (name, arg) in [("send", "label"), ("refresh", "other")] {
        c.actions.push(Action {
            name: name.into(),
            params: vec![param(arg)],
            requires: vec![],
            body: vec![],
            span,
        });
    }
    let mut ct = ComponentTypes::default();
    ct.name = c.name.clone();
    ct.props = vec![Ty::String, Ty::Bool];
    ct.actions = vec![vec![Ty::Number], vec![Ty::Bool]];
    let mut all = Types::default();
    all.shapes.map.insert(EXACT_RM_SHAPE.into(), vec![]);
    all.shapes.route_components.insert(c.name.clone());
    for slot in ["route", "label", EXACT_RM_RESOURCE] {
        all.shapes.route_slot = Some(slot.into());
        let reference = all.component_scope(&c, &ct);
        let values = [
            Expr::Ident("label".into(), span),
            Expr::Ident("context".into(), span),
            Expr::Ident(slot.into(), span),
            Expr::Ident(EXACT_RM_RESOURCE.into(), span),
            Expr::Ident("absent".into(), span),
            Expr::Some(Box::new(Expr::Bool(true, span)), span),
            Expr::Number(3.0, span),
            Expr::Str("a".into(), span),
            Expr::Bool(false, span),
            Expr::None(span),
            Expr::Hole(span),
        ];
        let exprs = values.iter().collect::<Vec<_>>();
        let mut loan = ComponentScope::new(&all, &c, &ct, &exprs);
        assert_eq!(loan.native.component(), reference.component());
        let first = loan.action(0).unwrap();
        let second = loan.action(1).unwrap();
        for name in [
            "label",
            "context",
            "send",
            "refresh",
            "route",
            EXACT_RM_RESOURCE,
            "absent",
        ] {
            assert_eq!(loan.native.lookup(name), reference.lookup(name));
            assert_eq!(second.lookup(name), reference.lookup(name));
        }
        assert_eq!(first.lookup("label"), Some((Ref::Param(0), &Ty::Number)));
        assert_eq!(second.lookup("other"), Some((Ref::Param(0), &Ty::Bool)));
        let expected = exprs
            .iter()
            .map(|e| contract_types::infer(e, &reference, &all.shapes).unwrap_or(Ty::Unknown))
            .collect::<Vec<_>>();
        assert_eq!(loan.infer(&exprs, &all.shapes), expected);
    }
}
