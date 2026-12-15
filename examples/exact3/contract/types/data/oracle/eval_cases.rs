#[cfg(not(ct_adapted))]
use super::*;
use crate::{
    harvest::record_bytes,
    schema_input::{Loan, Tree},
};
use crate::{Shapes, Ty};
use contract_syntax::{
    ast::vnext::{RefinementKind, RefinementTarget, ScalarRefinement},
    IdCarrier, Span,
};
use contract_syntax::{Expr, UnOp};
use exact_plan::Value;
fn site(i: u32) -> Span {
    Span::at(i, 1, i, i + 1)
}
fn option(t: Ty) -> Ty {
    Ty::Option(Box::new(t))
}
fn list(t: Ty) -> Ty {
    Ty::List(Box::new(t))
}
fn bounded(t: Ty, n: u32) -> Ty {
    Ty::BoundedList(Box::new(t), n)
}
fn field(n: &str, t: Ty) -> (String, Ty) {
    (n.to_string(), t)
}
fn colour() -> Ty {
    Ty::Enum(vec!["red".into(), "blue".into()])
}
fn point() -> Ty {
    Ty::Record("Point".into())
}
fn event() -> Ty {
    Ty::TaggedEnum("Event".into())
}
fn shapes() -> Shapes {
    let mut s = Shapes::default();
    s.map.insert(
        "Point".into(),
        vec![field("x", Ty::Number), field("y", option(Ty::String))],
    );
    s.map
        .insert("Wrap".into(), vec![field("a/~", list(point()))]);
    s.tagged_enums.insert(
        "Event".into(),
        vec![
            ("Off".into(), vec![]),
            (
                "On".into(),
                vec![field("x", Ty::Number), field("y", option(Ty::String))],
            ),
            (
                "Move".into(),
                vec![
                    field("p", point()),
                    field("ok", Ty::Bool),
                    field("c", colour()),
                    field("u", Ty::Unit),
                    field("s", Ty::String),
                    field("ns", list(Ty::Number)),
                ],
            ),
        ],
    );
    s
}
fn target(n: &str, kind: RefinementKind) -> ScalarRefinement {
    ScalarRefinement {
        target: if n == "item" {
            RefinementTarget::Data { name: n.into() }
        } else {
            RefinementTarget::ShapeField {
                shape: "Point".into(),
                field: n.into(),
            }
        },
        kind,
        span: site(99),
    }
}
fn probe(s: &Shapes, t: &Ty, raw: &str, e: Option<&Expr>, refs: &[ScalarRefinement]) {
    let display = if e.is_some() {
        "data item"
    } else {
        "user/π.json"
    };
    let q = Loan::new(e.is_some() as u32, "item", t, s, refs);
    let mut tree = Tree::default();
    if let Some(x) = e {
        tree.push(x)
    } else {
        let (status, bytes) = super::json_cases::answer(raw, display);
        assert_eq!(status, 0);
        tree.a = bytes
    }
    #[cfg(ct_adapted)]
    let (code, output) = crate::dt::ask(
        crate::dt::k::ct_data_eval,
        &q.p,
        &tree.a,
        &q.names,
        display,
        &q.bytes,
    );
    #[cfg(not(ct_adapted))]
    let (code, output) = {
        let mut fields = BTreeMap::new();
        let mut root = None;
        for r in refs {
            match &r.target {
                RefinementTarget::ShapeField { shape, field } => {
                    fields.insert((shape.as_str(), field.as_str()), r);
                }
                RefinementTarget::Data { name } if name == "item" => root = Some(&r.kind),
                _ => (),
            }
        }
        let span = site(1234);
        let result = if let Some(expr) = e {
            InlineEval {
                shapes: s,
                field_refinements: &fields,
                display,
                nodes: 0,
            }
            .eval(expr, t, "")
        } else {
            let v = JsonParser::new(raw, display, span).parse_root().unwrap();
            Validator {
                shapes: s,
                field_refinements: &fields,
                display,
                span,
                nodes: 0,
            }
            .validate(&v, t, "")
        }
        .and_then(|v| {
            if let Some(kind) = root {
                check_refinement_value(&v, kind, "", display, span)?
            }
            Ok(v)
        });
        match result {
            Ok(v) => (0, v.to_bytes()),
            Err(err) => {
                let code = [
                    "",
                    "data-type-mismatch",
                    "data-enum-value",
                    "data-nested-option",
                    "data-unsupported-type",
                    "data-list-maximum",
                    "data-unknown-field",
                    "data-missing-field",
                    "data-enum-variant",
                    "data-refinement-violated",
                    "data-const-expr",
                    "data-duplicate-key",
                    "data-too-large",
                    "data-invalid-value",
                ]
                .iter()
                .position(|id| *id == err.id)
                .unwrap() as u32;
                let at = if err.span == span {
                    u32::MAX
                } else {
                    tree.sites.iter().find(|(_, sp)| *sp == err.span).unwrap().0
                };
                let mut buf = at.to_le_bytes().to_vec();
                buf.extend(err.message.as_bytes());
                (code, buf)
            }
        }
    };
    record_bytes(
        "eval", &q.p, &tree.a, &q.names, display, &q.bytes, code, &output,
    )
}
pub fn run() {
    use Ty::*;
    let s = Shapes::default();
    let types = [
        Number,
        Bool,
        String,
        Unit,
        colour(),
        Id("S".into(), IdCarrier::String),
        Id("N".into(), IdCarrier::Number),
        option(Number),
        list(Number),
        bounded(Number, 1),
        point(),
        event(),
        Action(None),
        Unknown,
        option(option(String)),
    ];
    for t in &types {
        for raw in [
            "0", "-0", "null", "true", "false", "\"red\"", "\"bad\"", "[1,2]", "[]", "{}",
        ] {
            probe(&s, t, raw, None, &[])
        }
        for e in [
            Expr::None(site(1)),
            Expr::Number(-3.5, site(1)),
            Expr::Bool(true, site(1)),
            Expr::Str("red".into(), site(1)),
            Expr::Str("green".into(), site(1)),
            Expr::List(vec![], site(1)),
            Expr::Ident("absent".into(), site(1)),
        ] {
            probe(&s, t, "", Some(&e), &[])
        }
    }
    let s = shapes();
    for x in [
        "{}",
        "{\"x\":1}",
        "{\"y\":\"s\",\"x\":1}",
        "{\"x\":\"3\"}",
        "{\"x\":false,\"/y~\":[]}",
        "{\"\":1}",
    ] {
        probe(&s, &point(), x, None, &[])
    }
    for x in ["\"Off\"","\"On\"","\"x\"","0","{}","{\"$\":null}","{\"$\":\"On\",\"x\":2}","{\"$\":\"On\"}","{\"$\":\"Off\",\"x\":2}","{\"$\":\"Move\",\"c\":\"blue\",\"p\":{\"x\":4},\"u\":null,\"s\":\"x\",\"ns\":[1],\"ok\":true}","{\"x\":2,\"$\":\"On\",\"y\":\"x\"}"]{probe(&s,&event(),x,None,&[])}
    let range = RefinementKind::Range {
        min: -1.5,
        max: 3.25,
    };
    for x in [
        "-2",
        "-1.5",
        "3.25",
        "3.25001",
        "1e-20",
        "1.7976931348623157e308",
        "-5e-324",
    ] {
        probe(&s, &Number, x, None, &[target("item", range.clone())]);
        probe(
            &s,
            &Record("Wrap".into()),
            &format!("{{\"a/~\":[{{\"x\":0}},{{\"x\":{x}}}]}}"),
            None,
            &[target("x", range.clone())],
        )
    }
    for (t, x) in [
        (String, "\"\""),
        (String, "\"x\""),
        (list(Bool), "[]"),
        (list(Bool), "[true]"),
        (Number, "0"),
        (option(String), "\"\""),
    ] {
        probe(&s, &t, x, None, &[target("item", RefinementKind::NonEmpty)])
    }
    let expr = |t: Ty, e: Expr| probe(&s, &t, "", Some(&e), &[]);
    for n in [0., -3., f64::INFINITY, f64::NAN] {
        expr(
            Number,
            Expr::Unary(UnOp::Neg, Box::new(Expr::Number(n, site(2))), site(1)),
        );
    }
    let number = || Expr::Number(4., site(2));
    expr(
        Bool,
        Expr::Unary(UnOp::Not, Box::new(Expr::Bool(false, site(2))), site(1)),
    );
    expr(option(Number), Expr::Some(Box::new(number()), site(1)));
    for t in [list(Number), bounded(Number, 1), list(Bool)] {
        expr(
            t,
            Expr::List(vec![number(), Expr::Number(-2., site(3))], site(1)),
        )
    }
    let arg = |n: &str, i: u32| {
        Expr::NamedArg(n.into(), Box::new(Expr::Number(8., site(i + 1))), site(i))
    };
    expr(point(), Expr::Call("Other".into(), vec![], site(1)));
    for args in [
        vec![],
        vec![number()],
        vec![arg("x", 3)],
        vec![arg("z", 4)],
        vec![arg("x", 3), arg("x", 5)],
        vec![arg("y", 3), arg("x", 5)],
    ] {
        let call = Expr::Call("Point".into(), args, site(1));
        expr(point(), call.clone());
        probe(&s, &point(), "", Some(&call), &[target("x", range.clone())]);
    }
    for (t, bytes) in [
        (Number, Value::Number(-1.).to_bytes()),
        (bounded(Number, 2), vec![6, 0, 0, 0, 0]),
        (option(bounded(Number, 2)), vec![4]),
        (colour(), Value::str("red").to_bytes()),
    ] {
        let mut s = Shapes::default();
        s.static_data.insert("a".into(), (t.clone(), bytes.into()));
        for u in [
            t,
            Number,
            Bool,
            bounded(Number, 1),
            bounded(Number, 3),
            list(Number),
            option(list(Number)),
            Enum(vec!["blue".into()]),
        ] {
            probe(&s, &u, "", Some(&Expr::Ident("a".into(), site(1))), &[])
        }
    }

    for bytes in [
        vec![],
        vec![1],
        vec![1, 2],
        vec![0, 1],
        vec![0, 0, 0, 0, 0, 0, 0, 240, 127],
        vec![2, 1, 0, 0, 0, 255],
        vec![2, 1, 0, 0, 0, 97],
        vec![2, 0, 0, 0, 0],
        vec![6, 1],
        vec![7, 2, 0, 0, 0, 3, 5, 4],
        vec![6, 1, 0, 0, 0],
        vec![4, 5],
        vec![5; 66],
        vec![8],
        vec![255],
    ] {
        let mut s = Shapes::default();
        s.static_data.insert("a".into(), (Number, bytes.into()));
        probe(
            &s,
            &Number,
            "",
            Some(&Expr::Ident("a".into(), site(1))),
            &[],
        );
    }
    for t in [
        Id("ID".into(), IdCarrier::String),
        Record("T".into()),
        event(),
        Action(None),
        Action(Some(vec![Number, bounded(String, 1)])),
        Action(Some(vec![])),
    ] {
        let mut s = Shapes::default();
        s.static_data
            .insert("a".into(), (t.clone(), vec![3].into()));
        for u in [
            t,
            Id("Id".into(), IdCarrier::String),
            point(),
            TaggedEnum("T".into()),
            Action(Some(vec![Number, list(String)])),
            Action(None),
        ] {
            probe(&s, &u, "", Some(&Expr::Ident("a".into(), site(1))), &[]);
        }
    }
    probe(
        &s,
        &point(),
        "{\"x\":4}",
        None,
        &[
            target("x", range.clone()),
            target("x", RefinementKind::NonEmpty),
        ],
    );
    probe(
        &s,
        &Number,
        "8",
        None,
        &[
            target("item", RefinementKind::NonEmpty),
            target("item", range.clone()),
        ],
    );
    probe(&s, &Number, "", Some(&number()), &[target("item", range)]);
    probe(
        &s,
        &point(),
        "",
        Some(&Expr::Call(
            "Point".into(),
            vec![arg("x", 3), arg("zz", 5)],
            site(1),
        )),
        &[],
    );
    probe(
        &s,
        &Record("Wrap".into()),
        "{\"a/~\":[{\"x\":1},{\"y\":null}]}",
        None,
        &[],
    );
    probe(&s, &list(list(Number)), "[[0],[1,2,false]]", None, &[]);
    probe(
        &s,
        &list(Number),
        "[0,1,2,3,4,5,6,7,8,9,10,true]",
        None,
        &[],
    );

    for text in [
        "[{}]",
        "[1]",
        "[\"bad\"]",
        "[\"On\"]",
        "[{\"$\":\"On\"}]",
        "[{\"$\":\"On\",\"wrong\":1}]",
        "[{\"$\":\"Off\"}]",
    ] {
        probe(&s, &list(event()), text, None, &[]);
    }
    let empty = Shapes::default();
    probe(&empty, &list(event()), "[0]", None, &[]);
    probe(&empty, &list(point()), "[{}]", None, &[]);
    probe(&s, &list(point()), "[{}]", None, &[]);
    probe(&s, &list(point()), "[{\"q\":1}]", None, &[]);
    let mut nested = Shapes::default();
    nested.tagged_enums.insert("Zero".into(), vec![]);
    nested.tagged_enums.insert(
        "Mode".into(),
        vec![("A".into(), vec![field("x", Number)]), ("B".into(), vec![])],
    );
    nested.tagged_enums.insert(
        "Outer".into(),
        vec![
            ("Use".into(), vec![]),
            (
                "Ignore".into(),
                vec![
                    field("a", TaggedEnum("Zero".into())),
                    field("b", TaggedEnum("Mode".into())),
                    field("c", TaggedEnum("Missing".into())),
                    field("d", Record("No".into())),
                    field("e", Enum(vec![])),
                    field("id", Id("I".into(), IdCarrier::Number)),
                    field("st", Id("S".into(), IdCarrier::String)),
                    field("action", Action(None)),
                    field("unknown", Unknown),
                ],
            ),
        ],
    );
    probe(&nested, &TaggedEnum("Outer".into()), "\"Use\"", None, &[]);
    for (t, raw) in [
        (Number, "[0]"),
        (Bool, "[1]"),
        (String, "[true]"),
        (Unit, "[{}]"),
        (colour(), "[\"bad\"]"),
        (Unknown, "[{}]"),
        (option(option(Number)), "[null]"),
        (bounded(Number, 1), "[[1,2]]"),
    ] {
        probe(&s, &list(t), raw, None, &[])
    }
    let missing = Expr::Call("Point".into(), vec![], site(2));
    probe(
        &s,
        &list(point()),
        "",
        Some(&Expr::List(vec![missing], site(1))),
        &[],
    );
    for n in [0, 1, 2, 3] {
        let x = format!("[{}]", vec!["1"; n].join(","));
        probe(&s, &bounded(Number, 2), &x, None, &[]);
    }

    for call in [
        Expr::Call("Other".into(), vec![], site(2)),
        Expr::Call("Point".into(), vec![Expr::Number(0., site(3))], site(2)),
        Expr::Call("Point".into(), vec![arg("x", 3), arg("x", 5)], site(2)),
        Expr::Call("Point".into(), vec![arg("z", 3)], site(2)),
        Expr::Call("Point".into(), vec![arg("x", 3)], site(2)),
    ] {
        probe(
            &s,
            &list(point()),
            "",
            Some(&Expr::List(vec![call], site(1))),
            &[target("x", RefinementKind::Range { min: 0., max: 1. })],
        )
    }
    let mut rule = target("x", RefinementKind::Range { min: 0., max: 1. });
    rule.target = RefinementTarget::ShapeField {
        shape: "Event".into(),
        field: "x".into(),
    };
    probe(&s, &event(), "{\"$\":\"On\",\"x\":42}", None, &[rule]);
    for (n, last) in [(63, 3), (64, 4), (65, 3)] {
        let mut bytes = vec![5; n];
        bytes.push(last);
        let mut map = Shapes::default();
        map.static_data.insert("a".into(), (Number, bytes.into()));
        probe(
            &map,
            &Number,
            "",
            Some(&Expr::Ident("a".into(), site(1))),
            &[],
        )
    }
}
