use super::*;
use contract_syntax::TemplatePart::{Expr as Interp, Text};

fn put(dst: &mut Vec<u8>, tag: u8, payload: &[u8]) {
    dst.push(tag);
    dst.extend((payload.len() as u32).to_le_bytes());
    dst.extend(payload);
}

fn node(e: &mut Expr, dst: &mut Vec<u8>) {
    let at = Span::point((dst.len() + 1) as u32, 1);
    match e {
        Expr::Ternary(_, l, r, span)
        | Expr::Match {
            some: l,
            none: r,
            span,
            ..
        } => {
            *span = at;
            put(dst, 3, &[]);
            node(l, dst);
            node(r, dst);
        }
        Expr::Let { body, span, .. } => {
            *span = at;
            put(dst, 4, &[]);
            node(body, dst);
        }
        Expr::Template(parts, span) => {
            *span = at;
            let mut bytes = vec![];
            for p in parts {
                match p {
                    Text(s) => put(&mut bytes, 0, s.as_bytes()),
                    Interp(Expr::Str(s, _)) => put(&mut bytes, 1, s.as_bytes()),
                    Interp(Expr::Number(..)) => put(&mut bytes, 2, &[]),
                    Interp(_) => put(&mut bytes, 3, &[]),
                }
            }
            put(dst, 2, &bytes);
        }
        Expr::Str(s, span) => {
            *span = at;
            put(dst, 1, s.as_bytes());
        }
        _ => put(dst, 0, &[]),
    }
}

fn emit_rows(e: &Expr, rows: &[&Expr], dst: &mut Vec<u8>) {
    let pair = |r: &Expr| match r {
        Expr::Ternary(..) => 1,
        Expr::Match { .. } => 2,
        _ => 0,
    };
    for r in rows {
        assert_eq!(e.span(), r.span());
    }
    let mut left = Vec::new();
    let mut right = Vec::new();
    match e {
        Expr::Ternary(_, l, r, _)
        | Expr::Match {
            some: l, none: r, ..
        } => {
            dst.push(5);
            for row in rows {
                assert_eq!(pair(e), pair(row));
                match row {
                    Expr::Ternary(_, a, b, _)
                    | Expr::Match {
                        some: a, none: b, ..
                    } => {
                        left.push(&**a);
                        right.push(&**b);
                    }
                    _ => unreachable!(),
                }
            }
            emit_rows(l, &left, dst);
            emit_rows(r, &right, dst);
        }
        Expr::Let { body, .. } => {
            dst.push(5);
            for row in rows {
                let Expr::Let { body, .. } = row else {
                    panic!()
                };
                left.push(&**body);
            }
            emit_rows(body, &left, dst);
        }
        _ => {
            let refs: Vec<_> = match e {
                Expr::Template(parts, _) => parts
                    .iter()
                    .filter_map(|p| match p {
                        Interp(e) => Some(e),
                        _ => None,
                    })
                    .collect(),
                _ => vec![],
            };
            for row in rows {
                match row {
                    Expr::Str(s, _) => put(dst, 1, s.as_bytes()),
                    Expr::Number(n, _) if matches!(e, Expr::Str(..) | Expr::Template(..)) => {
                        dst.push(2);
                        dst.extend(n.to_le_bytes());
                    }
                    Expr::Template(parts, _) if *row != e => {
                        dst.push(3);
                        for p in parts {
                            match p {
                                Text(s) => put(dst, 1, s.as_bytes()),
                                Interp(v) => {
                                    let i = refs.iter().position(|&old| old == v).unwrap();
                                    dst.push(2);
                                    dst.extend((i as u32).to_le_bytes());
                                }
                            }
                        }
                        dst.push(0);
                    }
                    _ => {
                        assert_eq!(e, *row);
                        dst.push(0);
                    }
                }
            }
        }
    }
}

fn check(name: &str, mut e: Expr) {
    let mut input = vec![];
    node(&mut e, &mut input);
    let mut bytes = vec![];
    let code = match super::sides(name, &e) {
        Err(err) => {
            bytes = format!("{}\0{}", err.id, err.message).into_bytes();
            (u64::from(err.span.line) << 32) | bytes.len() as u64
        }
        Ok(None) => 0,
        Ok(Some(rows)) => {
            emit_rows(&e, &rows.iter().collect::<Vec<_>>(), &mut bytes);
            ((rows.len() as u64) << 32) | bytes.len() as u64
        }
    };
    emit("branches", name, &input, code, &bytes);
}

pub fn run() {
    let at = Span::point(1000, 1);
    let text = |s: &str| Text(s.into());
    let literal = |s: &str| Expr::Str(s.into(), at);
    let var = |s: &str| Expr::Ident(s.into(), at);
    let interp = || Interp(var("pad"));
    let ternary = |a, b| Expr::Ternary(Box::new(var("cond")), Box::new(a), Box::new(b), at);
    let choice = |a, b| Expr::Match {
        subject: Box::new(var("x")),
        var: "v".into(),
        some: Box::new(a),
        none: Box::new(b),
        span: at,
    };
    let local = |e| Expr::Let {
        name: "y".into(),
        value: Box::new(literal("ignored ignored")),
        body: Box::new(e),
        span: at,
    };
    let template = |p| Expr::Template(p, at);
    for name in [
        "gap",
        "padding",
        "border-radius",
        "margin-block",
        "overflow",
    ] {
        for e in [
            literal(""),
            literal(" "),
            literal("1px"),
            literal("a b"),
            literal("1px -0px 2"),
            literal("a b c d e"),
            literal("a / b"),
            var("y"),
            Expr::Number(8.0, at),
            template(vec![]),
            template(vec![text("1px")]),
            template(vec![interp(), text(" 0")]),
            template(vec![interp(), text("px 0")]),
            template(vec![text(" 1px "), interp(), text("% x")]),
            template(vec![text("a b c d "), interp(), text("px")]),
            template(vec![text("calc(2 / 3) "), interp(), text("em")]),
            template(vec![text("a /"), interp(), text("px")]),
            template(vec![
                Interp(literal("2")),
                text(" 1e2px "),
                Interp(Expr::Number(3.5, at)),
            ]),
            template(vec![text("top "), Interp(literal("x y"))]),
            template(vec![interp(), text("px "), Interp(var("w")), text("em")]),
        ] {
            check(name, e.clone());
            check(name, ternary(e.clone(), literal("0 0")));
            check(name, choice(literal("a"), local(e.clone())));
            check(
                name,
                local(ternary(
                    choice(literal("1 2"), e.clone()),
                    literal("1 2 3 4 5 6"),
                )),
            );
        }
    }
}
