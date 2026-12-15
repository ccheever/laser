use super::*;
use super::choice_input::Choices;
include!("state_choices.rs");

fn check(e: &Expr) {
    let rows = Choices::from_expr(e);
    let code = u64::from(metric_in(e)) | (u64::from(unset_in(e)) << 1);
    emit("state_choices", std::str::from_utf8(&rows.kinds).unwrap(), &rows.strings(), code, &[]);
}

pub fn run() {
    let at = Span::point(83, 1);
    let text = |s: &str| Expr::Str(s.into(), at);
    let mut cases = vec![Expr::None(at), Expr::Number(0.0, at), text(""), text("-exact-"),
                         text("-exact-list-row-inset"), text("-exact-unknown"), text("-EXACT-list-row-inset")];
    let yes = text("-exact-list-row-inset");
    let pair = |a: Expr, b: Expr| Expr::Ternary(Box::new(yes.clone()), Box::new(a), Box::new(b), at);
    let bound = |a: Expr| Expr::Let {
        name: "v".into(),
        value: Box::new(yes.clone()),
        body: Box::new(a),
        span: at,
    };
    for m in exact_kernel_style::generated::METRICS {
        let metric = text(&format!("-exact-{}", m.name));
        check(&metric);
        check(&bound(metric.clone()));
        check(&pair(Expr::None(at), metric));
        check(&text(&format!("-exact-{} ", m.name)));
    }
    cases.push(bound(Expr::None(at)));
    cases.push(bound(pair(Expr::None(at), yes.clone())));
    for a in &cases {
        check(a);
        for b in &cases {
            let arms = Expr::Match {
                subject: Box::new(yes.clone()),
                var: "x".into(),
                some: Box::new(a.clone()),
                none: Box::new(b.clone()),
                span: at,
            };
            check(&arms);
            check(&bound(arms.clone()));
            check(&pair(bound(arms), b.clone()));
        }
    }
}
