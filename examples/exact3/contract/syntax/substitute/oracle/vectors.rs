#![allow(unused_imports, dead_code, unused_mut)]
use contract_syntax::*;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
mod wire {
    include!("external.rs");
}
use wire::*;
include!("inputs.rs");

fn emit(mut w: Input) {
    w.lengths();
    let mut buf = Vec::new();
    for v in w.p.iter().chain(&w.rows) {
        buf.extend(v.to_le_bytes());
    }
    for v in w.cells {
        buf.extend(v.to_le_bytes());
    }
    for v in w.ranges {
        buf.extend(v.to_le_bytes());
    }
    buf.extend(w.kinds);
    for v in w.edges {
        buf.extend(v.to_le_bytes());
    }
    buf.extend(w.bytes);
    println!(
        "{}",
        buf.iter().map(|b| format!("{b:02x}")).collect::<String>()
    );
}
fn expression(text: &str) -> Expr {
    parse(&format!(
        "fn g(x: number) -> number = {text}\ncomponent A:\n  view:\n    text \"a\"\n"
    ))
    .unwrap()
    .fns[0]
        .body
        .clone()
}
fn subst(e: &Expr, map: &BTreeMap<String, Expr>) {
    let expected = inline::subst_values(e, map);
    let mut w = Input::new(0);
    w.p[6] = w.put(e);
    w.p[7] = w.map(map, 184);
    w.p[20] = w.put(&expected);
    assert_eq!(expected, w.run::<Expr>());
    emit(w);
}
fn share(e: &Expr) {
    let replies = RefCell::new(Vec::new());
    let expected = share_calls(e, &|n| {
        let yes = n == "f";
        replies.borrow_mut().push((n.to_owned(), yes));
        yes
    });
    let mut w = Input::new(6);
    w.p[6] = w.put(e);
    let answers = replies.into_inner();
    // Withhold replies in turn. A matching result alone would miss a
    // callback on the wrong name if it returned the same boolean.
    let replies = w.list(Vec::new());
    w.p[7] = replies;
    for (i, (name, reply)) in answers.iter().enumerate() {
        let d = w.invoke();
        assert_eq!(d.p[17], 40);
        assert_eq!(d.p[21] as usize, i);
        assert_eq!(&d.get::<String>(d.p[19]), name);
        w.edges.push(u32::from(*reply));
        w.ranges[2 * replies as usize + 1] += 1;
    }
    w.p[20] = w.put(&expected);
    let d = w.invoke();
    assert_eq!(d.p[17], 0);
    assert_eq!(d.p[21] as usize, answers.len());
    assert_eq!(expected, d.get::<Expr>(d.p[16]), "{e:?}");
    emit(w);
}
fn main() {
    budget_cases();
    action_cases();
    derives();
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..24 {
        let e = expr(&mut rng, 4);
        let mut m = BTreeMap::new();
        for n in NAMES {
            if rng.below(2) == 0 {
                m.insert(n.into(), expr(&mut rng, 2));
            }
        }
        subst(&e, &m);
    }
    let s = Span::point(2, 5);
    let id = |n: &str| Expr::Ident(n.into(), s);
    for n in ["pick", "x", "é"] {
        let m = BTreeMap::from([
            ("extra".to_string(), id(n)),
            ("pick".into(), id("other")),
            ("x@1".into(), id("x@1")),
        ]);
        subst(
            &Expr::Let {
                name: n.into(),
                value: Box::new(id("extra")),
                body: Box::new(Expr::Call(n.into(), vec![id(n), id("extra")], s)),
                span: s,
            },
            &m,
        );
        subst(
            &Expr::Arrow {
                params: vec![n.into(), format!("{n}@1")],
                body: Box::new(id("extra")),
                span: s,
            },
            &m,
        );
    }
    for src in CALLS {
        share(&expression(src));
    }
    for src in [
        "[f(x,1),f(x)]",
        "[f(x),f()]",
        "f(x)+f(x)+f(1)+f(1)",
        "f(x)>0 || f(x)>0",
        "f(x) + (match some(2) { case some(y) => f(x), case none => f(x) })",
        "[g(1),g(1)]",
    ] {
        share(&expression(src));
    }
}
fn derive(c: &Component) {
    let expected = inline::resolved_derives(c);
    let mut w = Input::new(8);
    w.p[6] = w.component(c);
    let d = w.invoke();
    match expected {
        Ok(v) => {
            d.check().unwrap();
            let indices: Vec<_> = v
                .iter()
                .map(|(b, _)| c.derives.iter().position(|a| std::ptr::eq(a, *b)).unwrap() as u32)
                .collect();
            let exprs: Vec<_> = v.into_iter().map(|(_, e)| e).collect();
            assert_eq!(indices, d.get::<Vec<u32>>(d.p[22]));
            assert_eq!(exprs, d.get::<Vec<Expr>>(d.p[16]), "{c:?}");
            w.p[20] = w.put(&exprs);
            w.p[23] = w.put(&indices);
        }
        Err(err) => {
            assert_eq!(err, d.check().unwrap_err());
            w.p[14] = match err.id {
                "type-duplicate-name" => 51,
                "type-derive-cycle" => 52,
                "syntax-derive-depth" => 53,
                "syntax-derive-size" => 54,
                _ => panic!(),
            };
            w.p[20] = w.put(&err.message);
            w.p[23] = w.put(&err.span);
        }
    }
    emit(w);
}
fn derives() {
    let mut c = parse("component Widget:\n  view:\n    text \"a\"\n")
        .unwrap()
        .components
        .remove(0);
    derive(&c);
    let s = Span::point(1, 2);
    let bind = |name: &str, expr| Binding {
        name: name.into(),
        expr,
        span: s,
    };
    c.states = vec![bind("state", expression("d"))];
    for src in [
        "x",
        "a",
        "a+a",
        "b+b",
        "a+b",
        "x > 0 ? b+b : a",
        "x > 0 ? a : a",
        "x > 0 && a+a",
        "match some(1) { case some(a) => a, case none => b }",
        "d",
    ] {
        c.derives = vec![
            bind("d", expression(src)),
            bind("b", expression("a+a")),
            bind("a", expression("f(x)")),
        ];
        derive(&c);
    }
    c.derives.push(c.derives[0].clone());
    derive(&c);
}
use contract_syntax::inline::calls;
fn actions(file: &File) {
    let mut w = Input::new(13);
    w.p[6] = w.file(file);
    w.p[7] = w.writes(file);
    let (expected, errors) = calls::expand_file(file);
    let d = w.invoke();
    let mut actual = file.clone();
    d.expanded(&mut actual);
    assert_eq!(expected.components[0].actions, actual.components[0].actions);
    assert_eq!(errors, d.errors());
    w.p[8] = u32::from(matches!(expected, std::borrow::Cow::Owned(_)));
    w.p[20] = w.put(&expected.components[0].actions);
    let ids = errors
        .iter()
        .map(|e| {
            let fields = [
                e.id.to_owned().write(&mut w),
                e.message.write(&mut w),
                e.span.write(&mut w),
            ];
            narrow(w.row(145, 0, &fields))
        })
        .collect();
    w.p[15] = w.list(ids);
    emit(w);
    let mut actions = expected.components[0].actions.clone();
    let mut w = Input::new(10);
    w.p[6] = w.put(&actions);
    calls::hygiene(&mut actions, &Default::default());
    w.p[20] = w.put(&actions);
    assert_eq!(actions, w.run::<Vec<Action>>());
    emit(w);
    let mut w = Input::new(9);
    w.p[6] = w.put(&actions[0].body);
    w.p[20] = u32::try_from(calls::size(&actions[0].body)).unwrap();
    assert_eq!(w.p[20], w.invoke().p[16]);
    emit(w);
}
fn ambiguous(file: &File) {
    let mut w = Input::new(11);
    w.p[6] = w.file(file);
    let expected = calls::ambiguous(file);
    let mut ids = Vec::new();
    for a in expected {
        let mut msg = Input::new(12);
        for doc in [&mut w, &mut msg] {
            let fields = [
                a.span.write(doc),
                a.name.write(doc),
                a.what.to_owned().write(doc),
                a.owner.write(doc),
                a.declared.write(doc),
            ];
            doc.p[16] = narrow(doc.row(124, 0, &fields));
        }
        ids.push(w.p[16]);
        msg.p[6] = msg.p[16];
        msg.p[20] = msg.put(&a.message());
        assert_eq!(a.message(), msg.run::<String>());
        emit(msg);
    }
    w.p[20] = w.list(ids);
    emit(w);
}
fn action_cases() {
    let mut f = parse(include_str!("actions.txt")).unwrap();
    actions(&f);
    let s = Span::point(5, 4);
    let cmd = |name: &str| Stmt::Command {
        name: name.into(),
        args: vec![],
        span: s,
    };
    f.components[0].actions[1].body = vec![cmd("start")];
    actions(&f);
    f.components[0].actions[1].body = vec![cmd("store")];
    actions(&f);
    f.components[0].actions[1].body = vec![Stmt::If {
        cond: Expr::Bool(true, s),
        then: vec![cmd("relay")],
        otherwise: vec![cmd("focus")],
        span: s,
    }];
    actions(&f);
    f.components[0].actions[2].name = "focus".into();
    ambiguous(&f);
    f.components[0].actions[2].name = "store".into();
    let p = Param {
        name: "focus".into(),
        ty: Some(TypeExpr::Action(None, s)),
        span: s,
    };
    f.components[0].props.push(p.clone());
    ambiguous(&f);
    f.components[0].props.clear();
    f.components[0].injects.push(p);
    ambiguous(&f);
    f.components[0].actions.truncate(1);
    f.components[0].actions[0].body = vec![cmd("focus")];
    actions(&f);
}
fn budget_cases() {
    let span = Span::point(1, 1);
    for n in [1023, 1024] {
        let mut f = parse(include_str!("actions.txt")).unwrap();
        f.components[0].actions.truncate(2);
        f.components[0].actions[1].body = vec![
            Stmt::Refresh {
                target: "r".into(),
                span
            };
            n
        ];
        let (expected, errors) = calls::expand_file(&f);
        let mut w = Input::new(13);
        w.p[6] = w.file(&f);
        let d = w.invoke();
        let mut actual = f.clone();
        d.expanded(&mut actual);
        assert_eq!(expected.components[0].actions, actual.components[0].actions);
        assert_eq!(errors, d.errors());
        eprintln!("caller {} errors {}", n + 1, errors.len());
    }
    for (depth, n) in [(100, 0), (101, 0), (0, 4095), (0, 4096)] {
        let mut f = parse(include_str!("actions.txt")).unwrap();
        let c = &mut f.components[0];
        let mut expr = Expr::None(span);
        for _ in 0..depth {
            expr = Expr::Some(Box::new(expr), span);
        }
        if n != 0 {
            expr = Expr::List(vec![expr; n], span);
        }
        c.derives = vec![Binding {
            name: "d".into(),
            expr,
            span,
        }];
        c.states[0].expr = Expr::Ident("d".into(), span);
        let mut w = Input::new(8);
        w.p[6] = w.component(c);
        let d = w.invoke();
        match inline::resolved_derives(c) {
            Ok(v) => {
                d.check().unwrap();
                assert_eq!(v[0].1, d.get::<Vec<Expr>>(d.p[16])[0]);
            }
            Err(err) => assert_eq!(err, d.check().unwrap_err()),
        }
        eprintln!("derive depth {depth} list {n} reply {}", d.p[17]);
    }
}
