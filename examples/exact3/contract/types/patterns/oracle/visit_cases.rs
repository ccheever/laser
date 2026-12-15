use super::*;
use crate::{match_arms as m, Ref, Scope, Sink};
use contract_syntax::ast::vnext::MatchPattern as P;
use contract_syntax::{Attr, EnumMatchArm, ViewMatchArm};
use std::collections::BTreeMap;
pub(crate) fn trace(family: u32, count: usize, when: bool, steps: Vec<u32>) {
    record(
        "visit",
        &[9, count as u32, family, when as u32],
        "",
        "",
        "",
        "",
        0,
        &steps
            .iter()
            .flat_map(|n| n.to_le_bytes())
            .collect::<Vec<_>>(),
    )
}
fn shadow(sh: &Shapes) {
    for r in [
        None,
        Some(Ref::Slot(0)),
        Some(Ref::Derive(1)),
        Some(Ref::Resource(0)),
        Some(Ref::Mutation(0)),
        Some(Ref::Action(0)),
        Some(Ref::Prop(0)),
        Some(Ref::Param(0)),
        Some(Ref::Item(0)),
        Some(Ref::Index(0)),
        Some(Ref::Bound(0)),
        Some(Ref::Local(0)),
    ] {
        for (name, bound) in [
            ("x", "x"),
            ("a@2", "a@2"),
            ("x#view1", "x#view1"),
            ("x#view0", "x#view0"),
            ("x#view0", "x"),
            ("x#view00", "x#view00"),
            ("aa@b#view0", "aa@b"),
            ("☁#view0", "☁"),
            ("#view0", ""),
            ("", "#"),
        ] {
            let mut sc = Scope::default();
            if let Some(r) = r {
                sc.push(vec![(bound.into(), r, Ty::Bool)])
            }
            let mut sink = Sink::default();
            m::check_view_let(
                name,
                &Expr::Bool(true, site(1)),
                &[],
                site(2),
                &sc,
                sh,
                &mut sink,
            );
            let observed = |key: &str| input::reference(sc.lookup(key).map(|v| v.0));
            let mut key = name;
            let mut mode = 0;
            if let (0, Some(s)) = (observed(name), name.strip_suffix("#view0")) {
                record("visit", &[0, 0], name, "", "", "", 2, s.as_bytes());
                key = s;
                mode = 1;
            }
            let err = sink.errors.first();
            record(
                "visit",
                &[mode, observed(key)],
                key,
                "",
                "",
                "",
                err.is_some() as u32,
                err.map_or(&[], |e| e.message.as_bytes()),
            )
        }
    }
}
fn subject(t: Ty, sh: &Shapes) {
    let mut sc = Scope::default();
    sc.push(vec![
        ("v".into(), Ref::Param(0), t.clone()),
        ("list".into(), Ref::Param(1), Ty::List(Box::new(Ty::Bool))),
    ]);
    let v = Expr::Ident("v".into(), site(1));
    let list = Expr::Ident("list".into(), site(3));
    for mode in 2..8 {
        let mut sink = Sink::default();
        let mut scopes = BTreeMap::new();
        let mut owner = false;
        match mode {
            2 => m::check_view_each(
                "x",
                Some("i"),
                &v,
                &Expr::Bool(true, site(5)),
                &[],
                &sc,
                sh,
                &mut sink,
            ),
            3 => m::check_view_each("x", None, &list, &v, &[], &sc, sh, &mut sink),
            4 => m::check_view_section(&[], Some(&v), &[], &sc, sh, &mut sink),
            5 => {
                let (some, none) = m::prepare_view_option_match(&v, "x", &sc, sh, &mut sink);
                #[cfg(not(record_vectors))]
                println!(
                    "option {:?} {:?}",
                    some.as_ref().map(|s| s.lookup("x")),
                    none.lookup("x")
                );
            }
            6 => {
                owner = m::collect_owner_each(
                    4,
                    "x",
                    Some("i"),
                    &v,
                    &[],
                    &sc,
                    sh,
                    &mut scopes,
                    &mut |_, _, _, _| true,
                )
            }
            7 => owner = m::prepare_owner_match(4, &v, "x", &sc, sh, &mut scopes).is_some(),
            _ => unreachable!(),
        }
        #[cfg(not(record_vectors))]
        println!(
            "owner {:?} {:?}",
            owner,
            scopes
                .iter()
                .map(|(k, s)| (*k, s.lookup("x"), s.lookup("i")))
                .collect::<Vec<_>>()
        );
        if crate::infer(&v, &sc, sh).is_err() {
            continue;
        }
        let e = sink.errors.first();
        let code = e.map_or(if owner { 8 } else { 0 }, |e| match e.id {
            "type-each-list" => 3,
            "type-cannot-infer" => 4,
            "type-each-key" => 5,
            "type-condition" => 6,
            "type-match-subject" => 7,
            _ => panic!("{:?}", e),
        });
        let tag = input::tag(&t);
        if mode < 6 {
            record(
                "visit",
                &[mode, tag, t.is_complete() as u32],
                if mode == 2 { "x" } else { "" },
                &t.to_string(),
                "",
                "",
                code,
                e.map_or(&[], |e| e.message.as_bytes()),
            )
        } else {
            record("visit", &[mode, tag, 1], "", "", "", "", code, &[])
        }
    }
}
fn walks(sh: &Shapes) {
    for t in [
        Ty::String,
        Ty::Enum(vec!["a".into()]),
        Ty::Unknown,
        Ty::Number,
    ] {
        let mut sc = Scope::default();
        sc.push(vec![("s".into(), Ref::Param(0), t.clone())]);
        let s = Expr::Ident("s".into(), site(1));
        for count in [0, 1, 4] {
            let mut exprs = vec![];
            let mut views = vec![];
            let mut attrs = vec![];
            for i in 0..count {
                let p = if i + 1 == count {
                    P::Wildcard
                } else {
                    P::StrLits(vec![["a", "b", "c"][i].into()])
                };
                let span = site(i as u32 + 5);
                exprs.push(EnumMatchArm {
                    pattern: p.clone(),
                    body: Expr::Bool(true, span),
                    span,
                });
                views.push(ViewMatchArm {
                    pattern: p,
                    body: vec![],
                    span,
                });
                attrs.push(Attr {
                    name: "tag".into(),
                    value: Expr::Ident(format!("bad{i}"), span),
                    span,
                    written: true,
                });
            }
            let mut sink = Sink::default();
            m::check_view_with_style(&attrs, &[], &sc, sh, &mut sink);
            for cond in [None, Some(&s)] {
                m::check_view_section(&attrs, cond, &[], &sc, sh, &mut sink)
            }
            m::check_view_match(&s, None, &views, site(10), &sc, sh, &mut sink);
            let result = m::infer_expr_match(&s, &s, None, &exprs, site(10), &sc, sh);
            #[cfg(not(record_vectors))]
            println!("view {:?} {:?}", sink.errors, result);
            for yes in [true, false] {
                let mut scopes = BTreeMap::new();
                let mut n = 0;
                let ok = m::collect_owner_match_arms(
                    5,
                    &s,
                    None,
                    &views,
                    &sc,
                    sh,
                    &mut scopes,
                    &mut |_, _, _, _| {
                        n += 1;
                        yes
                    },
                );
                #[cfg(not(record_vectors))]
                println!("arms {:?} {:?} {:?}", ok, n, scopes.keys());
                if let Ok(kind) = m::classify(&s, None, &sc, sh) {
                    record(
                        "visit",
                        &[8, input::kind_id(&kind), (n == 0 || yes) as u32],
                        "",
                        "",
                        "",
                        "",
                        if ok { 8 } else { 0 },
                        &[],
                    )
                }
            }
        }
    }
}
pub fn run() {
    let sh = super::arms::shape();
    shadow(&sh);
    walks(&sh);
    for t in super::resources::types() {
        subject(t, &sh)
    }
}
