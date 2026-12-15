use super::choice_input::Choices;
use super::*;

fn check(name: &str, e: &Expr) {
    let rows = Choices::from_expr(e);
    let mut bytes = vec![];
    let code = match literals(e) {
        Some(values) => {
            for (s, span) in &values {
                let i = rows
                    .nodes
                    .iter()
                    .position(|node| matches!(node, Expr::Str(t, at) if t==s && at==span))
                    .unwrap();
                bytes.extend((i as u32).to_le_bytes());
            }
            values.len() as u64 + 1
        }
        None => 0,
    };
    emit("literals", name, &rows.kinds, code, &bytes);
    bytes.clear();
    let code = match portable_literal(e, name) {
        Ok(()) => 0,
        Err(err) => {
            let i = rows
                .nodes
                .iter()
                .position(|node| node.span() == err.span)
                .unwrap();
            bytes = format!("{}\0{}", err.id, err.message).into_bytes();
            (((i + 1) as u64) << 32) | bytes.len() as u64
        }
    };
    emit("portable", name, &rows.kinds, code, &bytes);
}

pub fn run() {
    // All result spans are distinct, even for equal strings.
    let at = |i| Span::point(i, 2);
    let var = |i| Expr::Ident("x".into(), at(i));
    let leaf = |k, i| match k {
        0 => Expr::None(at(i)),
        1 => Expr::Str("none".into(), at(i)),
        2 => Expr::Str("".into(), at(i)),
        3 => var(i),
        4 => Expr::Template(vec![], at(i)),
        _ => Expr::Number(1.0, at(i)),
    };
    for a in 0..6 {
        check("touch-action", &leaf(a, 1));
        for b in 0..6 {
            for c in 0..3 {
                let e = Expr::Let {
                    name: "x".into(),
                    value: Box::new(var(20)),
                    body: Box::new(Expr::Ternary(
                        Box::new(var(21)),
                        Box::new(leaf(a, 1)),
                        Box::new(Expr::Match {
                            subject: Box::new(var(22)),
                            var: "t".into(),
                            some: Box::new(leaf(b, 2)),
                            none: Box::new(leaf(c, 3)),
                            span: at(4),
                        }),
                        at(5),
                    )),
                    span: at(6),
                };
                check("user-select", &e);
            }
        }
    }
}
