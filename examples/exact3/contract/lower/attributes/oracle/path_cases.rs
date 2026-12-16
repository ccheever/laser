// Only the differential probe supplies this checked route table.
pub(crate) fn path_types(types: &Types) -> Types {
    use contract_syntax::RouteParamKindAst as Kind;
    let mut t = types.clone();
    let shapes = &mut t.shapes;
    let routes = [("root", "/"), ("entry", "/é/:id")].map(|(name, pattern)| exact_route::Route {
        name: name.into(),
        pattern: pattern.into(),
        parent: None,
        tab: false,
        notfound: false,
        allowed_values: None,
    });
    shapes.routes = Some(exact_route::Table {
        routes: routes.into(),
    });
    shapes
        .route_param_kinds
        .insert(("entry".into(), "id".into()), Kind::SafeUint);
    for (name, kind) in [("z", Kind::Text), ("a", Kind::Bool)] {
        shapes
            .route_query_kinds
            .insert(("entry".into(), name.into()), kind);
    }
    t
}

fn checked_paths(l: &mut Lowerer<'_>, scope: &Scope) {
    use crate::attribute_path::{Loan, value};
    use contract_types::routes::{PathPart, expand_path};
    let span = Span::point(1, 1);
    let route = Expr::Str("entry".into(), Span::point(2, 1));
    let id = Expr::Number(3., Span::point(3, 1));
    let query = |key: &str, e, i| Expr::NamedArg(key.into(), Box::new(e), Span::point(i, 2));
    let text = Expr::Str("x/y".into(), Span::point(4, 1));
    let z = query("z", text.clone(), 5);
    let a = query("a", Expr::Bool(true, Span::point(6, 1)), 7);
    for args in [
        vec![],
        vec![id.clone()],
        vec![Expr::Str("root".into(), span)],
        vec![Expr::Str("unknown".into(), span)],
        vec![route.clone()],
        vec![route.clone(), id.clone()],
        vec![route.clone(), text.clone()],
        vec![route.clone(), id.clone(), z.clone(), a],
        vec![
            route.clone(),
            id.clone(),
            z.clone(),
            query("z", text.clone(), 8),
        ],
        vec![route.clone(), z, id.clone()],
        vec![route.clone(), id.clone(), query("a", text.clone(), 9)],
        vec![route.clone(), id, query("no", text, 10)],
    ] {
        let s = &l.types.shapes;
        let mut loan = Loan::new(&args, s);
        for (i, arg) in args.iter().enumerate().skip(1) {
            loan.reply(i, &contract_types::infer(value(arg), scope, s).unwrap());
        }
        let mut asm = exact_plan::asm::Asm::new();
        let actual = l.compile_path(&mut asm, &args, span, scope, &mut 0);
        let mut bytes = vec![];
        let mut pieces = vec![];
        let mut expected = exact_plan::asm::Asm::new();
        let code = match expand_path(&args, span, scope, s) {
            Ok(parts) => {
                assert!(matches!(actual, Ok(Ty::String)));
                l.attribute_path(&mut expected, &parts, scope, &mut 0)
                    .unwrap();
                for part in parts {
                    match part {
                        PathPart::Text(t) => {
                            let n = t.len() as u32;
                            pieces.extend([0, bytes.len() as u32 + 5, n]);
                            bytes.push(0);
                            bytes.extend(n.to_le_bytes());
                            bytes.extend(t.as_bytes());
                        }
                        PathPart::Segment(e) | PathPart::Query(e) => {
                            let kind = if matches!(part, PathPart::Segment(_)) {
                                1
                            } else {
                                2
                            };
                            let i =
                                args.iter().position(|a| std::ptr::eq(value(a), e)).unwrap() as u32;
                            pieces.extend([kind, i, 0]);
                            bytes.push(kind as u8);
                            bytes.extend(i.to_le_bytes());
                        }
                    }
                }
                0
            }
            Err(err) => {
                let got = actual.unwrap_err();
                assert_eq!(
                    (got.id, &got.message, got.span),
                    (err.id, &err.message, err.span)
                );
                bytes = err.message.into_bytes();
                if err.id == "route-unknown" {
                    1
                } else {
                    let i = args
                        .iter()
                        .position(|a| a.span() == err.span || value(a).span() == err.span)
                        .unwrap();
                    8 * i as u32
                        + match err.id {
                            "route-query-duplicate" => 2,
                            "type-argument"
                                if args[i].span() == err.span
                                    && !matches!(args[i], Expr::NamedArg(..))
                                    && i > 1 =>
                            {
                                3
                            }
                            "type-argument" => 4,
                            "route-query-unknown" => 5,
                            _ => panic!("{}", err.id),
                        }
                }
            }
        };
        assert_eq!(asm.finish(), expected.finish());
        answer(
            "expanded",
            format!(
                "cl_attributes_expanded(p:{},route:{},args:{},kinds:{},table:{},code:{code},expected:{},pieces:{})",
                words(&loan.p),
                lit(loan.name),
                lit(loan.args),
                lit(loan.kinds),
                lit(loan.table),
                lit(bytes),
                words(&pieces)
            ),
        );
    }
}
