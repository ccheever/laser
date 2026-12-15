use super::{write_input::Loan, Collections};
use crate::{harvest::record, Ref, Scope, Shapes, Ty};
use contract_syntax::{CollectionOp as Op, CollectionWrite, Expr, File, Span, Stmt};
fn probe(w: &CollectionWrite, args: &[Expr], scope: &Scope, s: &Shapes, site: Span) {
    let mut v = Loan::new(w, args, scope, s);
    let mut called = false;
    let at = Span::at(231, 4, 8, 2);
    let result = super::check_write(w, args, scope, s, site, |_| {
        called = true;
        ("state", at)
    });
    let send = |v: &Loan, code, msg: &str| {
        record(
            "write",
            &v.p,
            &v.pool,
            &w.target,
            v.name,
            v.key,
            code,
            msg.as_bytes(),
        )
    };
    if called {
        send(&v, 0xf0000000, "");
        v.shadow("state", at)
    }
    let owner = match &result {
        Err(e) => match e.id {
            "type-write-target" => {
                if called {
                    2
                } else {
                    1
                }
            }
            "lower-collection-served-write" => 3,
            "type-write-result-name" => 4,
            "type-write-argument" => 5,
            "type-write-remove-key" => 6,
            "type-write-add-key" if e.message.contains("omit it from") => 0,
            "type-write-add-key" if e.span == args[0].span() => 7,
            "type-write-add-key" => 8,
            "type-write-record" => 9,
            "type-write-set-key" => {
                if args.is_empty() {
                    11
                } else {
                    12
                }
            }
            "type-write-set-field" if e.message.starts_with("shape ") => 10,
            "type-write-set-field" if e.span == w.op_span => 13,
            "type-write-set-field" => {
                14 + args.iter().position(|a| a.span() == e.span).unwrap() as u32
            }
            _ => 0,
        },
        _ => 0,
    };
    if matches!(w.op, Op::Remove | Op::Set)
        && matches!(owner, 0 | 6 | 12 | 13 | 15..)
        && !matches!(args.first(),None|Some(Expr::NamedArg(..)) if w.op==Op::Set)
    {
        send(&v, 0xf0000001, "");
        let Ok(ty) = crate::infer(&args[0], scope, s) else {
            return;
        };
        v.inferred(&ty)
    }
    if owner != 0 {
        let e = result.unwrap_err();
        let span = match owner {
            1 | 2 => w.target_span,
            3 | 5 => site,
            4 => w.result.as_ref().unwrap().1,
            6 | 7 | 9 | 12 => args[0].span(),
            8 => {
                let Expr::Call(_, fields, _) = &args[0] else {
                    panic!()
                };
                fields[0].span()
            }
            10 | 11 | 13 => w.op_span,
            i => args[(i - 14) as usize].span(),
        };
        assert_eq!(e.span, span);
        send(&v, owner, &e.message);
        return;
    }
    let fields_result = match w.op {
        Op::Add | Op::Put => {
            let Expr::Call(n, fs, at) = &args[0] else {
                panic!()
            };
            let mode = if w.op == Op::Add {
                crate::records::Fields::Add(v.key)
            } else {
                crate::records::Fields::Put
            };
            crate::records::infer_fields(n, fs, *at, scope, s, mode).map(|_| ())
        }
        Op::Set => crate::records::infer_fields(
            &v.decl.unwrap().shape,
            &args[1..],
            w.op_span,
            scope,
            s,
            crate::records::Fields::Set(v.key),
        )
        .map(|_| ()),
        Op::Remove => Ok(()),
    };
    assert_eq!(format!("{fields_result:?}"), format!("{result:?}"));
    let code = match w.op {
        Op::Add => 0xf0000002,
        Op::Put => 0xf0000003,
        Op::Set => 0xf0000004,
        Op::Remove => {
            result.unwrap();
            0
        }
    };
    send(&v, code, "")
}
fn shapes(f: &File) -> Shapes {
    let mut s = Shapes::default();
    s.collections = Some(Box::new(Collections {
        declarations: f.collections().to_vec(),
        ..Default::default()
    }));
    for d in f.collections() {
        s.declared.insert(d.shape.clone());
        s.map.insert(
            d.shape.clone(),
            vec![(d.key.clone(), Ty::String), ("title".into(), Ty::String)],
        );
    }
    s
}
pub(crate) fn visit(f: &File) {
    let s = shapes(f);
    for (&site, w) in f.names.collection_writes() {
        for action in f.components.iter().flat_map(|c| &c.actions) {
            for stmt in &action.body {
                if let Stmt::Command { args, span, .. } = stmt {
                    if *span == site {
                        probe(w, args, &Scope::default(), &s, site)
                    }
                }
            }
        }
    }
}
pub(crate) fn extra() {
    let f = crate::harvest::origin();
    let mut s = shapes(&f);
    let at = |i: u32| Span::at(120 + i, 3, 6, 0);
    let mut w = CollectionWrite {
        target: "notes".into(),
        target_span: at(1),
        op: Op::Add,
        op_span: at(2),
        action: at(3),
        result: None,
    };
    let mut scope = Scope::default();
    scope.push(vec![(
        "color".into(),
        Ref::Slot(0),
        Ty::Enum(vec!["blue".into()]),
    )]);
    let key = Expr::Str("k".into(), at(4));
    let field = Expr::NamedArg("title".into(), Box::new(key.clone()), at(5));
    let bad = Expr::Bool(false, at(6));
    let other = Expr::Ident("color".into(), at(10));
    let ctor = |n: &str, args: Vec<Expr>| Expr::Call(n.into(), args, at(7));
    for op in [Op::Add, Op::Put, Op::Set, Op::Remove] {
        w.op = op;
        for args in [
            vec![],
            vec![field.clone()],
            vec![key.clone()],
            vec![key.clone(), field.clone()],
            vec![key.clone(), bad.clone()],
            vec![other.clone()],
            vec![bad.clone()],
            vec![other.clone(), field.clone()],
            vec![key.clone(), field.clone(), bad.clone()],
            vec![ctor("Note", vec![key.clone()])],
            vec![ctor("Note", vec![field.clone()])],
            vec![ctor("Other", vec![key.clone()])],
            vec![Expr::Ident("missing".into(), at(11))],
        ] {
            probe(&w, &args, &scope, &s, at(0))
        }
    }
    s.fns.insert("functionName".into(), (vec![], Ty::String));
    s.tagged_enums.insert("Choice".into(), vec![]);
    s.effects.insert("effect".into());
    for name in [
        "notes",
        "Note",
        "functionName",
        "Choice",
        "effect",
        "",
        "ok",
        "openUrl",
        "Notes",
        "pendingMoreX",
    ]
    .into_iter()
    .chain(contract_syntax::HOST_COMMANDS.iter().copied())
    .chain(contract_syntax::scope::STATUS_CALLS.iter().copied())
    .chain(exact_plan::Stdlib::ALL.iter().map(|x| x.name()))
    {
        w.result = Some((name.into(), at(9)));
        probe(&w, std::slice::from_ref(&key), &scope, &s, at(0))
    }
    w.result = None;
    w.op = Op::Set;
    s.map.get_mut("Note").unwrap().truncate(1);
    probe(&w, &[], &scope, &s, at(0));
    w.op = Op::Add;
    s.declared.clear();
    probe(&w, &[ctor("Note", vec![])], &scope, &s, at(0));
    s.collections.as_mut().unwrap().declarations[0].served = Some(contract_syntax::ServedFrom {
        source: "supply".into(),
        span: at(4),
        arguments: vec![],
    });
    probe(&w, &[], &scope, &s, at(0));
    scope.push(vec![("notes".into(), Ref::Slot(1), Ty::String)]);
    probe(&w, &[], &scope, &s, at(0));
    w.target_span = Span::at(2, 1, 8, 1);
    probe(&w, &[], &scope, &s, at(0));
}
