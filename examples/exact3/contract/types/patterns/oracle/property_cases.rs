use super::*;
use crate::{properties, ComponentTypes, Ref, Scope, Sink};
use contract_syntax::{
    Action, BinOp, Binding, Component, IdCarrier, MutationDecl, Param, PropertyDecl, PropertyForm,
    PropertyKind, PropertyLine, PropertyTest, RequiresClause, TypeExpr, UnOp,
};
#[cfg(record_vectors)]
pub(crate) fn head(c: &Component, p: &PropertyDecl, errors: &[TypeError], choice: u32) {
    let (mode, key) = input::header(p);
    let x = input::names(c, mode, false);
    let op = if errors.is_empty() {
        choice
    } else if choice == 0 {
        1
    } else {
        4
    };
    record(
        "property",
        &x.p,
        &x.a,
        key,
        &c.name,
        "",
        op,
        errors.first().map_or(&[], |e| e.message.as_bytes()),
    )
}
fn ident(name: &str, i: u32) -> Expr {
    Expr::Ident(name.into(), site(i))
}
fn old(name: &str, i: u32) -> Expr {
    Expr::Call("old".into(), vec![ident(name, i + 1)], site(i))
}
#[cfg(record_vectors)]
fn edits(c: &Component, e: &Expr, allow: bool) {
    let (x, spans) = input::tree(c, e, allow);
    let mut sink = Sink::default();
    let rewritten = properties::strip_old_calls(e, allow, c, &mut sink);
    fn diff(a: &Expr, b: &Expr, i: &mut u32, out: &mut Vec<u8>) {
        if std::mem::discriminant(a) != std::mem::discriminant(b) {
            assert!(matches!((a, b), (Expr::Call(..), Expr::Ident(..))));
            out.extend(i.to_le_bytes());
            *i += 2;
            return;
        }
        *i += 1;
        for (a, b) in a.operands().zip(b.operands()) {
            diff(a, b, i, out)
        }
    }
    let mut buf = vec![];
    let code = if let Some(r) = rewritten {
        diff(e, &r, &mut 0, &mut buf);
        0
    } else {
        let error = &sink.errors[0];
        buf.extend(error.message.as_bytes());
        spans.iter().position(|s| *s == error.span).unwrap() as u32 + 1
    };
    record("old", &x.p, &x.a, "", &c.name, "", code, &buf)
}
pub fn run() {
    let mut c = contract_syntax::parse("component App\n  view\n    text \"ok\"\n")
        .unwrap()
        .components
        .remove(0);
    let sh = Shapes::default();
    let mut ct = ComponentTypes::default();
    let mut sc = Scope::default();
    let mut vars = vec![];
    for (i, name) in ["s", "d", "m", "num", "unk"].into_iter().enumerate() {
        vars.push((
            name.into(),
            Ref::Param(i as u32),
            match name {
                "num" => Ty::Number,
                "unk" => Ty::Unknown,
                _ => Ty::Bool,
            },
        ))
    }
    sc.push(vars);
    let binding = |n: &str| Binding {
        name: n.into(),
        expr: Expr::Bool(true, site(2)),
        span: site(3),
    };
    c.states.push(binding("s"));
    c.derives.push(binding("d"));
    c.mutations.push(MutationDecl {
        name: "m".into(),
        shape: TypeExpr::Named("bool".into(), site(1)),
        mode: Default::default(),
        refreshes: vec![],
        then: None,
        span: site(3),
    });
    for (name, t) in [("z", Ty::String), ("go", Ty::Bool), ("go", Ty::Number)] {
        c.actions.push(Action {
            name: name.into(),
            params: vec![Param {
                name: "arg".into(),
                ty: None,
                span: site(10),
            }],
            requires: vec![],
            body: vec![],
            span: site(11),
        });
        ct.actions.push(vec![t]);
    }
    let check = |c: &Component| {
        let mut sink = Sink::default();
        properties::check_component_properties(c, &ct, &sc, &sh, &mut sink);
        #[cfg(not(record_vectors))]
        println!("properties {:?}", sink.errors);
        sink.errors
    };
    for (name, t) in [("s", Ty::Bool), ("num", Ty::Number), ("unk", Ty::Unknown)] {
        let e = ident(name, 55);
        c.requires = vec![RequiresClause {
            expr: e.clone(),
            span: site(56),
        }];
        let errors = check(&c);
        c.requires.clear();
        let t = crate::infer(&e, &sc, &sh).unwrap_or(t);
        record(
            "property",
            &[0, input::tag(&t)],
            "",
            &t.to_string(),
            "",
            "",
            if errors.is_empty() { 0 } else { 8 },
            errors.first().map_or(&[], |e| e.message.as_bytes()),
        );
        c.properties = vec![PropertyDecl {
            span: site(5),
            kind: PropertyKind::Always,
            name: "p".into(),
            lines: vec![PropertyLine {
                span: site(6),
                form: PropertyForm::Expr(e),
            }],
        }];
        let errors = check(&c);
        c.properties.clear();
        record(
            "property",
            &[1, input::tag(&t)],
            "",
            &t.to_string(),
            "",
            "",
            if errors.is_empty() { 0 } else { 9 },
            errors.first().map_or(&[], |e| e.message.as_bytes()),
        );
    }
    let mut lines = vec![];
    for name in ["s", "d", "m", "go", "absent"] {
        for mode in [6, 7] {
            let form = if mode == 6 {
                PropertyForm::OnlyWrites(vec![name.into()])
            } else {
                PropertyForm::Hold {
                    name: name.into(),
                    test: PropertyTest::Whole,
                }
            };
            let l = PropertyLine {
                span: site(12 + lines.len() as u32),
                form,
            };
            lines.push(l.clone());
            c.properties = vec![PropertyDecl {
                span: site(5),
                kind: PropertyKind::Always,
                name: "p".into(),
                lines: vec![l],
            }];
            let errors = check(&c);
            c.properties.clear();
            let x = input::names(&c, mode, mode == 7 && sc.lookup(name).is_some());
            record(
                "property",
                &x.p,
                &x.a,
                name,
                &c.name,
                "",
                if errors.is_empty() { 0 } else { mode },
                errors.first().map_or(&[], |e| e.message.as_bytes()),
            )
        }
    }
    let mut exprs = vec![
        ident("arg", 30),
        Expr::Call("old".into(), vec![], site(29)),
        Expr::Call("old".into(), vec![Expr::Bool(true, site(28))], site(29)),
        Expr::Call("old".into(), vec![ident("s", 25), ident("d", 26)], site(29)),
        Expr::Call("Old".into(), vec![], site(29)),
        Expr::NamedArg("x".into(), Box::new(ident("s", 30)), site(31)),
    ];
    for s in ["s", "m", "d", "absent", "go", "arg"] {
        let o = || Box::new(old(s, 41));
        exprs.extend([
            *o(),
            Expr::Some(o(), site(33)),
            Expr::List(vec![old("s", 34), *o()], site(32)),
            Expr::Unary(UnOp::Not, o(), site(31)),
            Expr::Binary(BinOp::Eq, o(), Box::new(old("m", 46)), site(39)),
            Expr::Ternary(
                Box::new(old("s", 32)),
                o(),
                Box::new(old("d", 47)),
                site(38),
            ),
            Expr::Member(o(), "a".into(), site(2)),
            Expr::Typed(o(), TypeExpr::Named("bool".into(), site(9)), site(10)),
            Expr::ParseId {
                entity: "Item".into(),
                carrier: IdCarrier::String,
                expr: o(),
                span: site(11),
            },
            Expr::Call("f".into(), vec![*o(), old("missing", 46)], site(13)),
            Expr::NamedArg("x".into(), Box::new(Expr::Some(o(), site(38))), site(2)),
            Expr::Match {
                subject: Box::new(Expr::None(site(25))),
                var: "y".into(),
                some: Box::new(Expr::List(vec![*o()], site(26))),
                none: Box::new(old("s", 28)),
                span: site(23),
            },
        ])
    }
    for e in exprs {
        #[cfg(record_vectors)]
        for allow in [false, true] {
            edits(&c, &e, allow)
        }
        lines.push(PropertyLine {
            span: site(70 + lines.len() as u32),
            form: PropertyForm::Expr(e),
        })
    }
    lines.push(PropertyLine {
        span: site(88),
        form: PropertyForm::Command {
            name: "a".into(),
            args: vec![],
        },
    });
    for (kind, name) in [
        (PropertyKind::After("go".into()), "P"),
        (PropertyKind::After("z".into()), "P"),
        (PropertyKind::After("d".into()), "P"),
        (PropertyKind::Clock, "P"),
        (PropertyKind::Always, "P"),
        (PropertyKind::NeverRefuses, "go"),
        (PropertyKind::NeverRefuses, "s"),
    ] {
        c.properties = vec![PropertyDecl {
            span: site(3),
            kind,
            name: name.into(),
            lines: lines.clone(),
        }];
        check(&c);
    }
}
