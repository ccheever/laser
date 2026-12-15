use super::*;
use contract_syntax::{BinOp, UnOp};
include!("state_choose_body.rs");
include!("state_choose_input.rs");

// Encode the tree the Rust method actually built. Check provenance of
// conditions, bound names, subjects, spans and all unmodified leaves.
fn encode(
    expr: &Expr,
    refs: &[&Expr],
    outer: Span,
    condition: &Expr,
    under: &Expr,
    bytes: &mut Vec<u8>,
) {
    let source = || refs.iter().position(|v| v.span() == expr.span()).unwrap();
    let mut put = |op: u32, source: usize| bytes.extend(((source as u32) << 4 | op).to_le_bytes());
    if expr == condition {
        put(2, 0);
        return;
    }
    if expr == under {
        put(3, 0);
        return;
    }
    let child = |e: &Expr, out: &mut Vec<u8>| encode(e, refs, outer, condition, under, out);
    match expr {
        Expr::Ternary(c, a, b, span) => {
            if *span == outer {
                put(8, 0);
                child(c, bytes);
            } else {
                let i = source();
                assert!(matches!(refs[i],Expr::Ternary(original,..) if c==original));
                put(4, i);
            }
            child(a, bytes);
            child(b, bytes);
        }
        Expr::Match {
            subject,
            var,
            some,
            none,
            ..
        } => {
            let i = source();
            assert!(matches!(refs[i],Expr::Match{subject:s,var:v,..} if subject==s && v==var));
            put(5, i);
            child(some, bytes);
            child(none, bytes);
        }
        Expr::Let {
            name, value, body, ..
        } if name == "$state-base" => {
            put(7, source());
            child(value, bytes);
            child(body, bytes);
        }
        Expr::Ident(n, _) if n == "$state-base" => put(6, source()),
        Expr::Binary(BinOp::And, a, b, s) => {
            assert_eq!(*s, outer);
            put(9, 0);
            child(a, bytes);
            child(b, bytes);
        }
        Expr::Unary(UnOp::Not, c, s) => {
            assert_eq!(*s, outer);
            put(10, 0);
            child(c, bytes);
        }
        _ => {
            if let Some(i) = refs
                .iter()
                .position(|v| matches!(v,Expr::Ternary(c,..) if **c==*expr))
            {
                put(11, i);
            } else {
                let i = source();
                assert_eq!(refs[i], expr);
                put(1, i);
            }
        }
    }
}

fn tree(shape: &mut std::str::Chars<'_>, ordinal: &mut u32) -> Expr {
    *ordinal += 1;
    let s = Span::point(*ordinal, 3);
    let kind = shape.next().unwrap();
    let leaf = Expr::Ident(format!("v{ordinal}"), s);
    match kind {
        'n' => Expr::None(s),
        'v' => leaf,
        'l' => Expr::Let {
            name: "local".into(),
            value: Box::new(leaf),
            body: Box::new(Expr::None(s)),
            span: s,
        },
        _ => {
            let a = Box::new(tree(shape, ordinal));
            let b = Box::new(tree(shape, ordinal));
            if kind == 't' {
                Expr::Ternary(Box::new(leaf), a, b, s)
            } else {
                Expr::Match {
                    subject: Box::new(leaf),
                    var: if kind == '$' {
                        "$state-base".into()
                    } else {
                        kind.to_string()
                    },
                    some: a,
                    none: b,
                    span: s,
                }
            }
        }
    }
}

fn sample(shape: &str, under: &Expr) {
    let mut chars = shape.chars();
    let value = tree(&mut chars, &mut 0);
    assert_eq!(chars.next(), None);
    let condition = Expr::Ident("on".into(), Span::point(501, 1));
    let outer = Span::point(502, 1);
    let (refs, nodes, text, reads) = state_inputs(&value, under);
    let mut data = vec![u8::from(matches!(under, Expr::None(_)))];
    data.extend((nodes.len() as u32).to_le_bytes());
    data.extend((text.len() as u32).to_le_bytes());
    for x in nodes {
        data.extend(x.to_le_bytes());
    }
    data.extend(text);
    data.extend(reads);
    let mut bytes = vec![];
    let status = match choose(condition.clone(), value.clone(), under.clone(), outer) {
        Ok(result) => {
            encode(&result, &refs, outer, &condition, under, &mut bytes);
            1
        }
        Err(e) => {
            assert_eq!(e.span, value.span());
            bytes.extend(format!("{}\0{}", e.id, e.message).as_bytes());
            2
        }
    };
    emit("state_choose", shape, &data, status, &bytes);
}

pub fn run() {
    let span = Span::point(503, 2);
    let var = |n: &str| Expr::Ident(n.into(), span);
    let bases = [
        Expr::None(span),
        var("x"),
        var("y"),
        Expr::Binary(BinOp::And, Box::new(var("x")), Box::new(var("y")), span),
        Expr::Let {
            name: "x".into(),
            value: Box::new(var("z")),
            body: Box::new(var("x")),
            span,
        },
        var("雪"),
    ];
    for shape in [
        "n",
        "v",
        "l",
        "tnv",
        "tvn",
        "tnn",
        "xnv",
        "xvn",
        "xtnvynv",
        "x$nvn",
        "tntnv",
        "ttvntnv",
        "ttttnvvtnvtnv",
        "tyvvn",
        "tnxnv",
        "tln",
        "t雪nvxvn",
    ] {
        for base in &bases {
            sample(shape, base);
        }
    }
    for a in ["t", "x", "y"] {
        for b in ["t", "x", "y"] {
            for leaves in ["nnn", "nvv", "vnv", "vvn", "vvv", "lnv"] {
                for base in &bases {
                    sample(&format!("{a}{b}{leaves}"), base);
                    sample(&format!("{a}{}{b}{}", &leaves[..1], &leaves[1..]), base);
                }
            }
        }
    }
}
