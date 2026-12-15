use attrs::Stream;
use contract_syntax::UnOp;

fn checked(answer: Result<(), LowerError>) -> (u64, String) {
    match answer {
        Ok(()) => (0, String::new()),
        Err(error) => {
            let mut bytes = error.id.as_bytes().to_vec();
            bytes.push(0);
            bytes.extend(error.message.as_bytes());
            (
                (u64::from(error.span.line) << 32) | bytes.len() as u64,
                hex(&bytes),
            )
        }
    }
}
fn packet(items: &[(&str, Expr)]) -> (Stream, Vec<Attr>) {
    let mut a = items
        .iter()
        .map(|(name, v)| Attr {
            name: name.to_string(),
            value: v.clone(),
            span: Span::default(),
            written: true,
        })
        .collect::<Vec<_>>();
    let stream = Stream::attrs(&a);
    for (attr, &p) in a.iter_mut().zip(&stream.offsets) {
        attr.span = Span::point(p, 1);
    }
    (stream, a)
}
fn validators() {
    let at = Span::default();
    let yes = Expr::Bool(true, at);
    let no = Expr::Bool(false, at);
    let dynamic = Expr::Ident("v".into(), at);
    let word = |s: &str| Expr::Str(s.into(), at);
    let num = |x| Expr::Number(x, at);
    let neg = |x| Expr::Unary(UnOp::Neg, Box::new(x), at);
    let list = |tag: &str, items: &[(&str, Expr)]| {
        let (s, a) = packet(items);
        let (code, bytes) = checked(private::validate_list(
            tag,
            &a,
            Span::point(s.data.len() as u32, 1),
        ));
        println!(
            "list\t{}\t{}\t{code}\t{bytes}",
            hex(tag.as_bytes()),
            hex(&s.data)
        );
    };
    for tag in ["list", "view"] {
        list(tag, &[]);
        for name in [
            "initial-item-count",
            "scroll-start",
            "estimated-item-height",
            "estimated-item-width",
            "item-height",
        ] {
            list(tag, &[(name, num(1.0))]);
            list(tag, &[("virtualized", no.clone()), (name, num(1.0))]);
            list(
                tag,
                &[
                    ("virtualized", no.clone()),
                    (name, num(1.0)),
                    ("virtualized", yes.clone()),
                ],
            );
        }
    }
    list(
        "list",
        &[
            ("scroll-start", dynamic.clone()),
            ("item-height", num(1.)),
            ("initial-item-count", num(1.)),
        ],
    );
    list(
        "list",
        &[
            ("virtualized", yes.clone()),
            ("estimated-item-width", num(1.)),
            ("estimated-item-height", num(0.)),
        ],
    );
    for v in [
        num(-1.),
        num(-0.),
        num(0.),
        num(1.),
        num(1.5),
        num(64.),
        num(65.),
        num(f64::NAN),
        num(f64::INFINITY),
        num(f64::from_bits(1)),
        neg(num(3.)),
        neg(neg(num(3.))),
        neg(num(-3.)),
        word("1"),
        yes.clone(),
        no.clone(),
        dynamic.clone(),
        Expr::None(at),
    ] {
        for name in [
            "initial-item-count",
            "estimated-item-height",
            "estimated-item-width",
        ] {
            list("list", &[("virtualized", yes.clone()), (name, v.clone())]);
        }
    }
    list("list", &[("scroll-start", num(0.)), ("scroll-start", num(1.))]);
    for tag in ["view", "dialog", "column"] {
        let t = tags::tag(tag).unwrap();
        let fixed = Stream::fixed(&t);
        for parent in [false, true] {
            for entries in [
                vec![],
                vec![("wrap-flow", word("both"))],
                vec![("wrap-flow", word("left"))],
                vec![("wrap-flow", dynamic.clone())],
                vec![("position", word("absolute")), ("wrap-flow", word("both"))],
                vec![("position", dynamic.clone()), ("wrap-flow", word("both"))],
                vec![
                    ("position", word("relative")),
                    ("wrap-flow", word("both")),
                    ("position", word("absolute")),
                ],
                vec![("wrap-flow", word("")), ("wrap-flow", word("both"))],
            ] {
                let (s, a) = packet(&entries);
                let (code, bytes) = checked(private::check_exclusion(&t, &a, parent));
                println!(
                    "wrap\t{}\t{}\t{parent}\t{code}\t{bytes}",
                    hex(&fixed.data),
                    hex(&s.data)
                );
            }
        }
    }
    for tag in ["row", "column", "view"] {
        for d in [
            "",
            "flex",
            "grid",
            "inline-flex",
            "inline-grid",
            "block",
            "dynamic",
            "absent",
        ] {
            let mut items = vec![];
            if d != "absent" {
                items.push(("display", word("grid")));
                items.push((
                    "display",
                    if d == "dynamic" {
                        dynamic.clone()
                    } else {
                        word(d)
                    },
                ));
            }
            let (s, a) = packet(&items);
            let answer = private::flex_container(tag, &a).unwrap_or_default();
            println!(
                "flex\t{}\t{}\t{}",
                hex(tag.as_bytes()),
                hex(&s.data),
                hex(answer.as_bytes())
            );
        }
    }
    for name in [
        "columns",
        "column-count",
        "column-width",
        "column-fill",
        "column-rule",
        "column-rule-width",
        "column-rule-style",
        "column-rule-color",
        "column-gap",
        "column",
        "display",
        "",
    ] {
        let (_, a) = packet(&[(name, num(1.))]);
        let (_, msg) = checked(private::multicol_on_flex("column", &a[0]));
        println!(
            "multicol\t{}\t{}\t{msg}",
            hex(b"column"),
            hex(name.as_bytes())
        );
    }
}
