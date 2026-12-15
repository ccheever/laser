use cs::{Stmt, TypeExpr};
include!("adapter/project.rs");
fn ast_vectors(cases: &mut BTreeSet<String>) {
    let p = Span::point(1, 1);
    for c in [cs::IdCarrier::String, cs::IdCarrier::Number] {
        cases.insert(format!(
            "cs_tree_test_carrier(tag: {}, expected: {})",
            c as u32,
            lit(c.to_string())
        ));
    }
    for alias in [None, Some(""), Some("renamed")] {
        let u = cs::UseName {
            name: "x".into(),
            alias: alias.map(String::from),
            span: p,
        };
        cases.insert(format!(
            "cs_use_name_local(name: 0, alias: {})=={}",
            alias.map_or(u32::MAX, |_| 1),
            (u.local() != "x") as u8
        ));
    }
    for a in [0, 1, 41, u32::MAX] {
        for b in [0, 1, 41, u32::MAX] {
            let mut x = cs::parse_source("fn f() -> number = 1\n", a).unwrap();
            let y = cs::parse_source("component App:\n  view:\n    text \"hi\"\n", b).unwrap();
            let conflict = x.names.extend(y.names).err().map_or(4294967296, u64::from);
            cases.insert(format!(
                "cs_tree_test_conflict(left: {a}, right: {b}, expected: {conflict})"
            ));
        }
    }
    let mut msg = |name: &str, list: Vec<&str>, props: u32, text: String| {
        let mut n = 0u8;
        let ends = list
            .iter()
            .map(|s| {
                n = n.checked_add(u8::try_from(s.len()).unwrap()).unwrap();
                n
            })
            .collect::<Vec<_>>();
        cases.insert(format!(
            "cs_tree_test_message(name: {}, data: {}, stops: {}, props: {props}, expected: {})",
            lit(name),
            lit(list.concat()),
            lit(ends),
            lit(text)
        ));
    };
    let mut file = cs::File::default();
    let mut c = cs::parse("component App:\n  view:\n    text \"hi\"\n")
        .unwrap()
        .components
        .remove(0);
    for names in [vec![], vec!["A"], vec!["A", "é", "A", ""]] {
        file.components = names
            .iter()
            .map(|name| {
                let mut value = c.clone();
                value.name = name.to_string();
                value
            })
            .collect();
        msg(
            "X",
            names.clone(),
            u32::MAX,
            file.unknown_component_message("X"),
        );
        c.persist = names
            .iter()
            .map(|name| cs::Persist {
                name: name.to_string(),
                span: p,
            })
            .collect();
        for key in ["", "é", "A", "a", "X"] {
            msg(
                key,
                names.clone(),
                u32::MAX - 1,
                if c.persists(key) {
                    "y".into()
                } else {
                    String::new()
                },
            );
        }
        c.props = names
            .iter()
            .map(|s| cs::Param {
                name: s.to_string(),
                ty: None,
                span: p,
            })
            .collect();
        for args in [vec![], vec!["B", "A"], vec!["", "é", "A"]] {
            let attrs = args
                .iter()
                .map(|s| Attr {
                    name: s.to_string(),
                    value: Expr::None(p),
                    span: p,
                    written: true,
                })
                .collect::<Vec<_>>();
            msg(
                &c.name,
                [names.clone(), args].concat(),
                u32::try_from(names.len()).unwrap(),
                c.missing_props_message(&attrs),
            );
        }
    }
    let mut query = |v: View, root: u32, result: Vec<u32>| {
        let c = v
            .cells
            .iter()
            .map(|&x| u32::try_from(x).unwrap())
            .collect::<Vec<_>>();
        cases.insert(format!(
            "cs_tree_test_ast(r: {}, c: {}, p: {}, e: {}, text: b\"\", a: {root}, expected: {})",
            words(&v.rows),
            words(&c),
            words(&v.ranges),
            words(&v.edges),
            words(&result)
        ));
    };
    use TypeExpr::*;
    for base in [
        Enum(vec![], p),
        Id("X".into(), cs::IdCarrier::Number, p),
        Named("Y".into(), p),
        Action(None, p),
        Action(Some(vec![]), p),
        Infer(p),
    ] {
        for ty in [
            base.clone(),
            Option(Box::new(base.clone()), p),
            List(Box::new(base.clone()), p),
            BoundedList(Box::new(base.clone()), 1.try_into().unwrap(), p),
            Action(Some(vec![Infer(p), base.clone()]), p),
            Action(Some(vec![base, Infer(p)]), p),
        ] {
            let mut v = View::default();
            type_id(&mut v, &ty);
            query(v, ty.contains_enum() as u32, vec![]);
        }
    }
    let assign = |i| Stmt::Assign {
        target: format!("x{i}"),
        expr: Expr::None(p),
        span: Span::point(i, 1),
    };
    let send = |i| Stmt::Send {
        target: format!("t{i}"),
        source: "s".into(),
        args: vec![],
        span: Span::point(i, 1),
    };
    let call = |i, body| Stmt::Call {
        action: format!("a{i}"),
        args: vec![],
        body,
        authored: 0,
        curried: 0,
        binding: None,
        span: Span::point(i, 1),
    };
    let body = vec![
        assign(1),
        Stmt::If {
            cond: Expr::None(p),
            then: vec![call(2, vec![call(3, vec![send(4)]), assign(5)])],
            otherwise: vec![send(6)],
            span: p,
        },
        Stmt::Match {
            subject: Expr::None(p),
            some: ("i".into(), vec![assign(7)]),
            none: vec![send(8)],
            span: p,
        },
        Stmt::MatchArms {
            subject: Expr::None(p),
            outcome: None,
            arms: [assign(9), send(10)]
                .into_iter()
                .map(|s| cs::StmtMatchArm {
                    pattern: cs::MatchPattern::Wildcard,
                    span: p,
                    body: vec![s],
                })
                .collect(),
            span: p,
        },
        Stmt::Refresh {
            target: "r".into(),
            span: p,
        },
        Stmt::More {
            target: "r".into(),
            span: p,
        },
        Stmt::Retry {
            target: "r".into(),
            span: p,
        },
        Stmt::Command {
            name: "c".into(),
            args: vec![],
            span: p,
        },
        Stmt::Let {
            name: "x".into(),
            expr: Expr::None(p),
            span: p,
        },
    ];
    let action = cs::Action {
        name: "a".into(),
        params: vec![],
        requires: vec![],
        body,
        span: p,
    };
    let mut v = View::default();
    let mut refs = vec![];
    let list = statements(&mut v, &mut refs, &action.body);
    let lookup = |name: &str| {
        refs.iter()
            .position(|s| match s {
                Some(
                    Stmt::Assign { target, .. }
                    | Stmt::Send { target, .. }
                    | Stmt::Call { action: target, .. },
                ) => target == name,
                _ => false,
            })
            .unwrap()
            .try_into()
            .unwrap()
    };
    let out = action
        .effects()
        .iter()
        .flat_map(|e| {
            [
                lookup(e.target),
                e.call.map_or(u32::MAX, |(s, _)| lookup(s)),
                e.send as u32,
            ]
        })
        .collect();
    query(v, list, out);
}
