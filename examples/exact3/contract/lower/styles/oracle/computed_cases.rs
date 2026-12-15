use super::*;
use contract_syntax::{
    BinOp,
    TemplatePart::{Expr as Interp, Text},
};

fn at(n: u32) -> Span {
    Span::point(n, 1)
}
fn s(t: &str) -> Expr {
    Expr::Str(t.into(), at(100))
}
fn var(name: &str, id: u32) -> Expr {
    Expr::Ident(name.into(), at(id))
}
fn call(name: &str, id: u32) -> Expr {
    Expr::Call(name.into(), vec![], at(id))
}
fn add(a: Expr, b: Expr, id: u32) -> Expr {
    Expr::Binary(BinOp::Add, Box::new(a), Box::new(b), at(id))
}
fn choice(a: Expr, b: Expr) -> Expr {
    Expr::Ternary(
        Box::new(var("condition", 500)),
        Box::new(a),
        Box::new(b),
        at(200),
    )
}
fn binding(name: &str, value: Expr, body: Expr) -> Expr {
    Expr::Let {
        name: name.into(),
        value: Box::new(value),
        body: Box::new(body),
        span: at(300),
    }
}
fn template(a: &str, e: Expr, b: &str) -> Expr {
    Expr::Template(vec![Text(a.into()), Interp(e), Text(b.into())], at(40))
}
fn check(name: &str, e: Expr, defs: &[(String, Expr)]) {
    let body = |f: &str| defs.iter().find(|(k, _)| k == f).map(|(_, b)| b);
    let graph = computed::Graph::build(&e, &body);
    let mut bytes = vec![];
    let code = match super::computed_list(name, &e, &body) {
        Ok(()) => 0,
        Err(err) => {
            let index = graph
                .spans
                .iter()
                .position(|&span| span == err.span)
                .unwrap()
                + 1;
            bytes = format!("{}\0{}", err.id, err.message).into_bytes();
            ((index as u64) << 32) | bytes.len() as u64
        }
    };
    emit(
        if graph.nodes.len() > 400 {
            "possibilities"
        } else {
            "computed"
        },
        name,
        &graph.nodes,
        code,
        &bytes,
    );
}
pub fn run() {
    let defs = vec![
        ("single".into(), s("a")),
        ("list".into(), s("a b")),
        ("branch".into(), choice(s("a"), s("a b"))),
        ("local".into(), var("x", 50)),
        ("bound".into(), binding("x", s("a b"), var("x", 51))),
        ("recursive".into(), call("recursive", 52)),
    ];
    for name in [
        "gap",
        "padding",
        "border-radius",
        "border-color",
        "padding-block",
        "inset",
    ] {
        for e in [
            s("a b"),
            var("x", 1),
            call("unknown", 2),
            call("list", 3),
            call("branch", 4),
            call("recursive", 5),
            call("bound", 6),
            choice(s("a b"), s("1 2 3 4 5")),
            choice(call("list", 7), call("list", 8)),
            choice(call("single", 9), call("branch", 10)),
            Expr::Match {
                subject: Box::new(s("ignored")),
                var: "x".into(),
                some: Box::new(s("a b")),
                none: Box::new(call("list", 11)),
                span: at(240),
            },
            binding("x", s("a b"), var("x", 12)),
            binding("x", s("a b"), call("local", 13)),
            binding("x", s("a b"), binding("x", s("a"), var("x", 14))),
            binding("x", s("a"), binding("y", s("a b"), var("x", 15))),
            binding("x", s("a b"), binding("y", var("x", 16), var("y", 17))),
            binding("x", s("a b"), choice(s("1"), add(var("x", 18), s(""), 19))),
            add(choice(s("a "), s("")), choice(s(""), s(" ")), 93),
            add(choice(s(""), s("a ")), choice(s(""), s("b")), 94),
            add(choice(s("a"), s("b")), choice(s(""), s(" c")), 20),
            add(s("a"), var("x", 21), 22),
            add(var("x", 23), s(" y"), 24),
            add(s("calc("), add(call("list", 25), s(")"), 26), 27),
            template("", call("list", 28), "px 0"),
            template("calc(", call("list", 29), ") 0"),
            template("a ", var("x", 30), ""),
            template("a ", var("x", 31), "px"),
            template(" ", s("a b"), " "),
            template("x", s("a"), " y"),
            template("", choice(s("1"), s("a b")), "px"),
            Expr::Template(vec![], at(41)),
        ] {
            check(name, e, &defs);
        }
    }
    for a in [
        "",
        "a",
        " ",
        "a ",
        "a(",
        "a((",
        "a(b ",
        "a) ",
        "a\u{b}",
        "a\u{c}",
        "x\u{2003}",
    ] {
        for b in [
            "", " b", "b", " b c", ")", " 1)", " 1) 2", ") 3", "x\u{a0}y",
        ] {
            check("margin", add(s(a), s(b), 32), &[]);
        }
    }
    for n in [7, 8, 9] {
        let mut chain = Vec::new();
        for i in 0..n {
            let body = if i + 1 == n {
                s("a")
            } else {
                call(&format!("f{}", i + 1), 61 + i)
            };
            chain.push((format!("f{i}"), body));
        }
        check("overflow", call("f0", 60), &chain);
    }
    for n in [62, 63, 64] {
        let mut value = s("z");
        for _ in 0..n {
            value = choice(value, s("x"));
        }
        check("gap", add(value, s(""), 91), &[]);
    }
    for n in [5, 6, 7] {
        let mut value = s("");
        for i in 0..n {
            value = add(value, choice(s("a"), s("b")), 70 + i);
        }
        check("gap", value.clone(), &[]);
        check("gap", add(choice(value, s("c")), s(""), 90), &[]);
    }
}
