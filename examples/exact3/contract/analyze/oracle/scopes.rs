use contract_syntax::{ast::vnext::MatchPattern, Expr};
pub fn operands(e: &Expr) -> Vec<(&Expr, Vec<&str>)> {
    e.scoped_operands()
        .map(|(child, binds)| (child, binds.iter().collect()))
        .collect()
}
pub fn bindings(pattern: &MatchPattern) -> Vec<&str> {
    pattern.bindings().iter().map(String::as_str).collect()
}

pub fn cases() {
    use super::shallow::Shallow;
    use contract_syntax::{
        ast::vnext::*, BinOp, IdCarrier, Span, TemplatePart as Part, TypeExpr, UnOp,
    };
    fn emit(input: &Shallow<'_>, expected: Vec<usize>) {
        let b = &input.data;
        println!(
            "[{:?},{:?},{:?},{:?},{:?}]",
            b.p, b.cells, b.ranges, b.edges, expected
        )
    }
    let s = Span::point(1, 1);
    let child = || Box::new(Expr::Hole(s));
    let names = || vec!["item".to_owned(), "idx".to_owned()];
    let variant = || MatchPattern::Variant {
        qualifier: None,
        variant: "Ok".into(),
        bindings: names(),
    };
    let patterns = || {
        [
            variant(),
            MatchPattern::Wildcard,
            MatchPattern::StrLits(names()),
        ]
    };
    for pat in patterns() {
        let mut b = Shallow::default();
        b.arm(&pat, 71);
        let mut expected = vec![71, bindings(&pat).len()];
        expected.extend(0..bindings(&pat).len());
        emit(&b, expected)
    }
    let mut exprs = vec![
        Expr::Number(-0., s),
        Expr::Str("".into(), s),
        Expr::Template(
            vec![
                Part::Text("a".into()),
                Part::Expr(*child()),
                Part::Text("b".into()),
                Part::Expr(*child()),
                Part::Text("c".into()),
            ],
            s,
        ),
        Expr::Bool(false, s),
        Expr::None(s),
        Expr::List(vec![], s),
        Expr::List(vec![*child(); 18], s),
        Expr::Some(child(), s),
        Expr::Ident("id".into(), s),
        Expr::Member(child(), "n".into(), s),
        Expr::RecordUpdate {
            base: child(),
            fields: vec![*child(), *child()],
            span: s,
        },
        Expr::Call("f".into(), vec![*child()], s),
        Expr::NamedArg("n".into(), child(), s),
        Expr::Unary(UnOp::Neg, child(), s),
        Expr::Binary(BinOp::Add, child(), child(), s),
        Expr::Ternary(child(), child(), child(), s),
        Expr::Match {
            subject: child(),
            var: "x".into(),
            some: child(),
            none: child(),
            span: s,
        },
        Expr::ParseId {
            entity: "a".into(),
            carrier: IdCarrier::String,
            expr: child(),
            span: s,
        },
        Expr::EnumVariant {
            enum_name: "e".into(),
            variant: "v".into(),
            args: vec![*child()],
            span: s,
        },
        Expr::Hole(s),
        Expr::OutcomeIs {
            subject: child(),
            variant: OutcomeVariant::Ok,
            span: s,
        },
        Expr::Arrow {
            params: names(),
            body: child(),
            span: s,
        },
        Expr::Let {
            name: "x".into(),
            value: child(),
            body: child(),
            span: s,
        },
        Expr::Typed(child(), TypeExpr::Infer(s), s),
    ];
    for mode in 0..3 {
        let outcome = (mode != 0).then(|| {
            Box::new(OutcomeSubject {
                name: "x".into(),
                is_mutation: false,
                gate: (mode == 2).then(child),
            })
        });
        let arms = patterns()
            .into_iter()
            .map(|pattern| EnumMatchArm {
                pattern,
                body: *child(),
                span: s,
            })
            .collect();
        exprs.push(Expr::EnumMatch {
            subject: child(),
            outcome,
            arms,
            span: s,
        });
    }
    for e in exprs {
        let mut b = Shallow::default();
        b.expr(&e);
        let mut expected = vec![];
        for (child, names) in operands(&e) {
            expected.push(
                b.children
                    .iter()
                    .position(|&c| std::ptr::eq(c, child))
                    .unwrap(),
            );
            expected.push(names.len());
            expected.extend(
                names
                    .into_iter()
                    .map(|name| b.names.iter().position(|&n| std::ptr::eq(name, n)).unwrap()),
            );
        }
        emit(&b, expected)
    }
}
