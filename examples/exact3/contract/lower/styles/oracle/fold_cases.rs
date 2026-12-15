use super::*;
use contract_syntax::{BinOp, UnOp};
mod projection {
    include!("fold_graph.rs");

    #[derive(Default)]
    struct Roots(std::collections::HashMap<String, usize>);

    impl Roots {
        fn previous(&mut self, data: &[u8], at: usize, name: &str) -> Option<u32> {
            use std::collections::hash_map::Entry;
            match self.0.entry(name.to_owned()) {
                Entry::Occupied(entry) => {
                    let first = *entry.get();
                    Some(u32::from_le_bytes(data[first..first + 4].try_into().unwrap()))
                }
                Entry::Vacant(entry) => {
                    entry.insert(at);
                    None
                }
            }
        }
    }
}
mod families { include!("family_inputs.rs"); }

fn check(e: &Expr, functions: &[FnDecl], modes: &[u8]) {
    let lookup = |name: &str| functions.iter().find(|f| f.name == name).map(|f| (f, &f.body));
    let graph = projection::FoldGraph::build(e, &lookup);
    for &mode in modes {
        let mut bytes = vec![];
        let code = if mode == 3 {
            match condition(e, &lookup) {
                Ok(Some(flag)) => { bytes.push(u8::from(flag)); 0 }
                Ok(None) => 1,
                Err(limit) => 1 + kind(limit),
            }
        } else {
            let result = match mode {
                0 => constant(e, functions),
                1 => constant_template(e, &lookup),
                2 => computed_string(e, &lookup),
                _ => unreachable!(),
            };
            match result {
                Some(t) => { bytes.extend(t.as_bytes()); 0 }
                None => 1,
            }
        };
        emit("fold", std::str::from_utf8(&[mode]).unwrap(), &graph.data, code, &bytes);
    }
}

pub fn run() {
    let defs = "fn double(x: number) -> number = x + x\n\
                fn twice(x: string) -> string = x + x\n\
                fn fade(b: bool) -> number = b ? 1 : 0\n";
    for (_, n, cases) in families::families() {
        assert_eq!(n, cases.len());
        for expr in cases {
            let source = format!("{defs}fn test() -> bool = {expr}\n");
            let file = contract_syntax::parse(&source).unwrap();
            check(&file.fns.last().unwrap().body, &file.fns, &[0, 3]);
        }
    }
    let at = Span::point(2, 1);
    let var = |s: &str| Expr::Ident(s.to_owned(), at);
    let string = |s: &str| Expr::Str(s.to_owned(), at);
    let num = |x| Expr::Number(x, at);
    let flag = |x| Expr::Bool(x, at);
    let bin = |op, a, b| Expr::Binary(op, Box::new(a), Box::new(b), at);
    let bind = |name: &str, a, b| Expr::Let {
        name: name.into(), value: Box::new(a), body: Box::new(b), span: at,
    };
    let call = |name: &str, args| Expr::Call(name.into(), args, at);
    let mut fns = contract_syntax::parse(&format!(
        "{defs}fn pair(x: string, y: string) -> string = x + y\n\
         fn scope() -> string = \"abc\"\nfn cycle() -> string = \"abc\"\n"
    )).unwrap().fns;
    fns[4].body = var("hidden");
    fns[5].body = call("cycle", vec![]);
    let all = &[0, 1, 2, 3];
    for expr in [
        string("a\0b"), Expr::None(at), var("missing"), flag(true), num(-0.0),
        Expr::Template(vec![], at), call("unknown", vec![]), call("double", vec![]),
        call("cycle", vec![]), call("pair", vec![string("a"), string("b")]),
        bind("hidden", string("yes"), call("scope", vec![])),
        bind("x", string("outer"), call("pair", vec![string("inner"), var("x")])),
        bind("x", string("a"), bind("x", string("b"), var("x"))),
        bind("x", string("a"), bin(BinOp::Add, bind("x", string("b"), var("x")), var("x"))),
        bin(BinOp::And, flag(false), var("unknown")),
        bin(BinOp::Or, flag(true), call("cycle", vec![])),
        bin(BinOp::Eq, num(1.0), flag(true)),
        bin(BinOp::Ne, string("false"), flag(false)),
        bin(BinOp::Lt, string("a"), string("b")),
        Expr::Unary(UnOp::Neg, Box::new(flag(true)), at),
        Expr::Unary(UnOp::Not, Box::new(num(0.0)), at),
        Expr::Ternary(Box::new(flag(false)), Box::new(call("cycle", vec![])), Box::new(flag(true)), at),
        Expr::Ternary(Box::new(num(0.0)), Box::new(flag(false)), Box::new(flag(true)), at),
        Expr::Template(vec![TemplatePart::Text("é".into()), TemplatePart::Expr(string("😀")),
                            TemplatePart::Text("!".into())], at),
        Expr::Template(vec![TemplatePart::Expr(num(-1.0e21)), TemplatePart::Text("/".into()),
                            TemplatePart::Expr(flag(true)), TemplatePart::Expr(call("twice",vec![string("a")]))], at),
    ] { check(&expr, &fns, all); }
    for i in 0..18 {
        let mut expr = flag(true);
        for _ in 0..i {
            expr = call("twice",vec![expr]);
        }
        check(&expr, &fns, &[3]);
    }
    for a in [num(1.0), flag(false), string("x"), var("v")] {
        for b in [num(2.0), flag(true), string("y"), var("v")] {
            for op in [BinOp::Eq, BinOp::Ne, BinOp::And, BinOp::Or, BinOp::Add] {
                check(&bin(op, a.clone(), b.clone()), &fns, &[0,2,3]);
            }
        }
    }
}
