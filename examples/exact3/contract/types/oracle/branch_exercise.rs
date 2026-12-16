use crate::{infer_recording_ternaries, Scope, Shapes};
use contract_syntax::{Expr, Span, TypeExpr};
use std::collections::HashMap;

fn show(e: &Expr) {
    let mut memo = HashMap::new();
    let result = infer_recording_ternaries(e, &Scope::default(), &Shapes::default(), &mut memo);
    // Include absence, explicit failure and success for each individual
    // occurrence. Every expression deliberately has the same source span.
    let mut todo = vec![e];
    let mut rows = vec![];
    while let Some(item) = todo.pop() {
        rows.push(memo.get(&(item as *const Expr)));
        match item {
            Expr::Ternary(c, a, b, _) => todo.extend([&**b, &**a, &**c]),
            Expr::Match {
                subject,
                some,
                none,
                ..
            } => todo.extend([&**none, &**some, &**subject]),
            Expr::Let { value, body, .. } => todo.extend([&**body, &**value]),
            Expr::Typed(value, ..) | Expr::Some(value, _) => todo.push(value),
            _ => (),
        }
    }
    println!("recording {result:?} {rows:?} {}", memo.len());
}

pub(super) fn observe() {
    let s = Span::point(4, 9);
    let b = Expr::Bool(true, s);
    let n = Expr::Number(2.0, s);
    let bad = Expr::Ident("undefined_name".into(), s);
    let x = Expr::Ident("x".into(), s);
    let t = |c: Expr, a: Expr, d: Expr| Expr::Ternary(Box::new(c), Box::new(a), Box::new(d), s);
    let m = |subject: Expr, a: Expr, d: Expr| Expr::Match {
        subject: Box::new(subject),
        var: "x".into(),
        some: Box::new(a),
        none: Box::new(d),
        span: s,
    };
    let bind = |v: Expr, body: Expr| Expr::Let {
        name: "x".into(),
        value: Box::new(v),
        body: Box::new(body),
        span: s,
    };
    let good = t(b.clone(), n.clone(), n.clone());
    let failed = t(b.clone(), n.clone(), b.clone());
    let subject = Expr::Some(Box::new(good.clone()), s);
    for v in [&n, &bad, &b, &good, &failed] {
        show(&t(v.clone(), good.clone(), failed.clone()));
        show(&t(b.clone(), v.clone(), good.clone()));
        show(&t(b.clone(), good.clone(), v.clone()));
        show(&m(v.clone(), x.clone(), good.clone()));
        show(&bind(v.clone(), m(subject.clone(), x.clone(), x.clone())));
        show(&bind(
            n.clone(),
            t(b.clone(), bind(v.clone(), x.clone()), x.clone()),
        ));
        show(&Expr::Typed(
            Box::new(v.clone()),
            TypeExpr::Named("number".into(), s),
            s,
        ));
    }
    show(&t(
        t(b.clone(), b.clone(), b.clone()),
        good.clone(),
        good.clone(),
    ));
    show(&m(subject.clone(), x.clone(), x.clone()));
    show(&m(subject.clone(), x.clone(), b.clone()));
    show(&m(subject.clone(), good.clone(), good.clone()));
    let mut nested = good;
    for _ in 0..128 {
        nested = t(b.clone(), nested, n.clone());
    }
    show(&nested);
}
