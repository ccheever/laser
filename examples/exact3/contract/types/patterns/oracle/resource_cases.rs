use super::*;
use crate::{each, owned, persist, ComponentTypes, Ref, Scope, Sink, Types};
use contract_syntax::{
    Binding, Expanded, File, IdCarrier, OwnedRow, Owner, Persist, Placeholder, ResourceDecl,
    ResourceEach, ResourcePages, TypeExpr,
};
pub fn resource() -> ResourceDecl {
    ResourceDecl {
        name: "r#2".into(),
        source: "api".into(),
        args: vec![],
        identity: None,
        shape: TypeExpr::Named("number".into(), site(1)),
        placeholder: None,
        each: None,
        pages: None,
        transient: false,
        keep: false,
        gate: None,
        span: site(1),
    }
}
fn list() -> ResourceEach {
    ResourceEach {
        item: "x".into(),
        list: Expr::Ident("list".into(), site(2)),
        key: None,
        span: site(3),
    }
}
fn pages() -> ResourcePages {
    ResourcePages {
        cursor: "cursor".into(),
        cursor_ty: TypeExpr::Named("number".into(), site(7)),
        page: "page".into(),
        params: vec![],
        prev: None,
        next: Expr::None(site(5)),
        max_pages: 7,
        span: site(6),
    }
}
fn args(r: &ResourceDecl, sc: &Scope, sh: &Shapes) {
    let (inner, errors) = each::args_scope(r, sc, sh);
    let bound = inner.as_ref().and_then(|s| s.lookup("x"));
    let cursor = inner.as_ref().and_then(|s| s.lookup("cursor"));
    #[cfg(not(record_vectors))]
    println!(
        "scope {:?} {:?} {:?} {errors:?}",
        inner.is_some(),
        bound,
        cursor
    );
    let mode = if cursor.is_some() {
        4
    } else if bound.is_some() {
        5
    } else {
        0
    };
    record(
        "each",
        &input::each(2, r, &Ty::Unknown),
        "",
        "",
        "",
        "",
        mode,
        &[],
    );
    if mode != 5 {
        return;
    }
    let e = r.each.as_ref().unwrap();
    let Ok(t) = crate::infer(&e.list, sc, sh) else {
        return;
    };
    let fail = errors.iter().find(|er| er.span == e.list.span());
    let op = fail.map_or(8, |er| match er.id {
        "type-cannot-infer" => 7,
        "type-resource-for-list" => 6,
        _ => unreachable!(),
    });
    record(
        "each",
        &[3, input::tag(&t), t.is_complete() as u32],
        &r.name,
        &e.item,
        &t.to_string(),
        "",
        op,
        fail.map_or(&[], |e| e.message.as_bytes()),
    );
    let (t, at) = match &e.key {
        Some(expr) => {
            let Ok(t) = crate::infer(expr, inner.as_ref().unwrap(), sh) else {
                return;
            };
            (t, expr.span())
        }
        None => (bound.unwrap().1.clone(), e.span),
    };
    let fail = errors.iter().find(|er| er.span == at);
    record(
        "each",
        &[4, input::tag(&t), e.key.is_some() as u32],
        &r.name,
        &e.item,
        &t.to_string(),
        "",
        fail.map_or(0, |_| if e.key.is_some() { 9 } else { 10 }),
        fail.map_or(&[], |e| e.message.as_bytes()),
    )
}
pub fn types() -> Vec<Ty> {
    let v = vec![
        Ty::Number,
        Ty::Bool,
        Ty::String,
        Ty::Id("User".into(), IdCarrier::String),
        Ty::Enum(vec!["a".into()]),
        Ty::Unit,
        Ty::Record("Box".into()),
        Ty::TaggedEnum("U".into()),
        Ty::Unknown,
        Ty::Action(None),
        Ty::Action(Some(vec![Ty::Number])),
        Ty::List(Box::new(Ty::Number)),
        Ty::Option(Box::new(Ty::Unknown)),
    ];
    let mut out = v.clone();
    for t in v {
        out.push(Ty::List(Box::new(t.clone())));
        out.push(Ty::BoundedList(Box::new(t.clone()), 2));
        out.push(Ty::Option(Box::new(t)))
    }
    out
}
fn resources() {
    let sh = Shapes::default();
    for mask in 0..4 {
        let mut r = resource();
        if mask & 1 != 0 {
            r.each = Some(list())
        }
        if mask & 2 != 0 {
            r.pages = Some(pages())
        }
        let empty = Scope::default();
        args(&r, &empty, &sh);
        if let Some(p) = r.pages.as_mut() {
            p.cursor_ty = TypeExpr::Named("Missing".into(), site(2));
            args(&r, &empty, &sh)
        }
        for (i, t) in types().into_iter().enumerate() {
            let v = each::visible(&r, t.clone());
            let a = each::answer(&r, &t);
            let op = if v == t {
                0
            } else if matches!(v, Ty::BoundedList(..)) {
                1
            } else {
                2
            };
            record("each", &input::each(0, &r, &t), "", "", "", "", op, &[]);
            record(
                "each",
                &input::each(1, &r, &t),
                "",
                "",
                "",
                "",
                if a == t { 0 } else { 3 },
                &[],
            );
            let mut sc = Scope::default();
            sc.push(vec![
                ("list".into(), Ref::Param(1), t.clone()),
                ("key".into(), Ref::Param(2), t.clone()),
            ]);
            r.gate = Some(Expr::Ident("key".into(), site(9)));
            let gate = each::gate(&r, &sc, &sh).err();
            if crate::infer(r.gate.as_ref().unwrap(), &sc, &sh).is_ok() {
                record(
                    "each",
                    &[5, input::tag(&t)],
                    &r.name,
                    "",
                    &t.to_string(),
                    "",
                    gate.as_ref().map_or(0, |_| 11),
                    gate.as_ref().map_or(&[], |e| e.message.as_bytes()),
                );
            }
            #[cfg(not(record_vectors))]
            println!("reply {i} {v:?} {a:?} {gate:?}");
            if mask == 1 {
                for key in [None, Some("key"), Some("x"), Some("missing")] {
                    r.each.as_mut().unwrap().key = key.map(|n| Expr::Ident(n.into(), site(8)));
                    args(&r, &sc, &sh)
                }
            }
        }
    }
}
fn placement(f: &File) {
    let mut ty = Types::default();
    let mut ex = Expanded::default();
    let row = OwnedRow {
        name: "r#2".into(),
        component: "Screen".into(),
        span: site(4),
        shown: None,
    };
    ex.owned.push(row.clone());
    for route in [false, true] {
        if route {
            ty.shapes.route_components.insert(row.component.clone());
        }
        for src in [
            "api",
            "exactTransport",
            "exactMIDI",
            "exactActivities",
            "startActivity",
            "updateActivity",
            "endActivity",
            "exactAccount",
            "exactSignIn",
            "exactSignOut",
            "exactTime",
            "exactDelivery",
            "exactCanvasPerformance",
            "exactPage",
            "exactViewport",
            "exactSurface",
            "ExactTime",
        ] {
            for kind in 0..9 {
                let mut r = resource();
                r.source = src.into();
                match kind {
                    1 => r.args.push(Expr::Bool(true, site(1))),
                    2 => {
                        r.placeholder = Some(Placeholder {
                            source: "cache".into(),
                            args: vec![],
                            span: site(3),
                        })
                    }
                    3 => r.each = Some(list()),
                    4 => r.pages = Some(pages()),
                    5 => r.gate = Some(Expr::Bool(false, site(1))),
                    6 => r.name = "other".into(),
                    7 => r.name = "r".into(),
                    _ => {}
                }
                ex.owned[0].name = if kind == 7 {
                    "r".into()
                } else {
                    row.name.clone()
                };
                ex.root.resources = vec![r];
                if kind == 8 {
                    let mut ignored = resource();
                    ignored.name = "not-r".into();
                    ex.root.resources.insert(0, ignored)
                }
                if kind == 0 {
                    ex.root.resources.push(resource())
                }
                let mut sink = Sink::default();
                owned::host_rows_by_placement(f, &ty, &ex, &mut sink);
                let mut x = input::resources(&ex);
                x.p[0] = route as u32;
                let e = sink.errors.first();
                record(
                    "owned",
                    &x.p,
                    &x.a,
                    &ex.owned[0].name,
                    &row.component,
                    &f.components[0].name,
                    e.is_some() as u32,
                    e.map_or(&[], |e| e.message.as_bytes()),
                );
                #[cfg(not(record_vectors))]
                println!("placement {:?}", sink.errors)
            }
        }
    }
}
fn settings(mut f: File) {
    let mut ex = Expanded::default();
    let mut ty = Types::default();
    let root = f.components[0].name.clone();
    let mut child = f.components[0].clone();
    child.name = "Child".into();
    child.persist = vec![
        Persist {
            name: "child".into(),
            span: site(1),
        },
        Persist {
            name: "☁".into(),
            span: site(2),
        },
    ];
    f.components.push(child);
    for (i, name) in ["a", "a", "b", "a", "c"].into_iter().enumerate() {
        ex.root.states.push(Binding {
            name: name.into(),
            expr: Expr::None(site(1)),
            span: site(i as u32 + 20),
        });
        ex.owners
            .push(if i == 0 { Owner::Instance } else { Owner::Root })
    }
    for (i, name) in ["a", "missing", "b", "c"].into_iter().enumerate() {
        ex.root.persist.push(Persist {
            name: name.into(),
            span: site(11 + i as u32),
        })
    }
    for (i, t) in types().into_iter().enumerate() {
        let mut ct = ComponentTypes::default();
        ct.slots = vec![
            Ty::Unit,
            t.clone(),
            Ty::Record("R".into()),
            Ty::String,
            Ty::Action(None),
        ];
        if i % 3 == 0 {
            ct.slots.truncate(2)
        }
        ty.components = if i == 0 { vec![] } else { vec![ct] };
        let mut sink = Sink::default();
        persist::check(&f, &ty, &ex, &mut sink);
        for (row, e) in f.components[1].persist.iter().zip(&sink.errors) {
            assert_eq!(e.id, "type-persist-child");
            record(
                "persist",
                &[1],
                &root,
                "Child",
                &row.name,
                "",
                1,
                e.message.as_bytes(),
            )
        }
        #[cfg(record_vectors)]
        {
            let e = persist::test_refusal("s", &t);
            let (p, b, c) = input::persist(&t);
            record(
                "persist",
                &p,
                "s",
                &b,
                &c,
                "",
                if e.is_some() { 2 } else { 0 },
                e.as_deref().unwrap_or("").as_bytes(),
            )
        }
        #[cfg(not(record_vectors))]
        println!("persist {:?}", sink.errors)
    }
}
pub fn run() {
    let f = contract_syntax::parse("component App\n  view\n    text \"ok\"\n").unwrap();
    resources();
    placement(&f);
    settings(f)
}
