use cs::{Expr, Span};
include!("adapter/packed.rs");
include!("adapter/controls.rs");
use cs::Attr;
fn words(data: &[u32]) -> String {
    lit(data
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect::<Vec<_>>())
}
fn control_vectors(cases: &mut BTreeSet<String>) {
    let p = Span::point(1, 1);
    let string = |s: &str| Expr::Str(s.into(), p);
    let ident = |s: &str| Expr::Ident(s.into(), p);
    let none = || Expr::None(p);
    let ternary = |a, b| Expr::Ternary(Box::new(none()), Box::new(a), Box::new(b), p);
    let types = [
        "checkbox",
        "radio",
        "file",
        "range",
        "date",
        "time",
        "datetime-local",
        "select",
        "iframe",
        "field",
        "markdown",
    ];
    cases.insert(format!(
        "cs_tree_eq(a: CS_TREE_CONTROLS, b: {})",
        lit(types.join("\0") + "\0")
    ));
    for s in types.into_iter().chain(["", "Field", "text"]) {
        cases.insert(format!(
            "cs_edits_text({})=={}",
            lit(s),
            cs::edits_text(Some(s))
        ));
    }
    let mut exprs = Vec::new();
    let mut attrs = vec![vec![]];
    let attr = |name: &str, value| Attr {
        name: name.into(),
        value,
        span: p,
        written: true,
    };
    for word in types.into_iter().chain([
        "", "button", "submit", "reset", "image", "none", "password", "text", "é",
    ]) {
        for s in [word.to_string(), word.to_ascii_uppercase()] {
            exprs.push(string(&s));
            attrs.push(vec![attr("type", string(&s))]);
        }
    }
    for (tag, word) in [
        ("scroll", "document"),
        ("input", "switch"),
        ("input", "multiple"),
        ("scroll", "multiple"),
        ("input", "document"),
        ("div", "switch"),
        ("input", "Switch"),
    ] {
        for e in [ident(word), string(word)] {
            for (name, answer) in [
                ("is_scroll_document", cs::is_scroll_document(tag, &e)),
                ("is_input_switch", cs::is_input_switch(tag, &e)),
                ("is_input_multiple", cs::is_input_multiple(tag, &e)),
            ] {
                cases.insert(format!(
                    "cs_{name}(tag: {}, variant: {}, word: {})=={answer}",
                    lit(tag),
                    if position(&e).0 == 7 { 7 } else { 1 },
                    lit(word)
                ));
            }
        }
    }
    for value in [none(), string("none"), string("NONE"), string("radio")] {
        attrs.push(vec![
            attr("x", none()),
            attr("markup", value.clone()),
            attr("markup", string("none")),
        ]);
        attrs.push(vec![
            attr("Type", string("file")),
            attr("type", value),
            attr("type", string("time")),
        ]);
    }
    let code = |s: Option<&str>| {
        s.map_or(u32::MAX, |s| {
            types
                .iter()
                .position(|&v| v == s)
                .unwrap()
                .try_into()
                .unwrap()
        })
    };
    for row in attrs {
        let (bytes, f) = control_args(&row);
        for tag in ["input", "textarea", "iframe", "select", "INPUT", "div"] {
            if row.len() == 1 && tag != "input" {
                continue;
            }
            cases.insert(format!(
                "cs_tree_test_controls(tag: {}, data: {}, fields: {}, a: {}, b: {})",
                lit(tag),
                lit(&bytes),
                words(&f),
                code(cs::input_control(tag, &row)),
                code(cs::payload_control(tag, &row))
            ));
        }
    }
    for a in ["text", "Submit", "radio"] {
        for b in ["password", "IMAGE", "date"] {
            let (x, y) = (string(a), string(b));
            exprs.push(ternary(x.clone(), y.clone()));
            exprs.push(Expr::Match {
                subject: Box::new(none()),
                var: "".into(),
                some: Box::new(x.clone()),
                none: Box::new(y.clone()),
                span: p,
            });
            exprs.push(Expr::EnumMatch {
                subject: Box::new(none()),
                outcome: None,
                arms: [x.clone(), y.clone()]
                    .into_iter()
                    .map(|body| cs::EnumMatchArm {
                        pattern: cs::MatchPattern::Wildcard,
                        body,
                        span: p,
                    })
                    .collect(),
                span: p,
            });
            exprs.push(Expr::Let {
                name: "".into(),
                value: Box::new(string("reset")),
                body: Box::new(ternary(x, y)),
                span: p,
            });
        }
    }
    exprs.push(none());
    exprs.push(ident("text"));
    for e in &exprs {
        let mut v = View::default();
        v.control(e);
        let a = cs::unsupported_input_type(e).map_or(u32::MAX, |s| {
            v.strings
                .iter()
                .position(|&t| std::ptr::eq(s, t))
                .unwrap()
                .try_into()
                .unwrap()
        });
        let b = cs::text_input_type(e) as u32;
        let c = v
            .cells
            .into_iter()
            .map(|x| u32::try_from(x).unwrap())
            .collect::<Vec<_>>();
        cases.insert(format!(
            "cs_tree_test_type(r: {}, c: {}, p: {}, e: {}, text: {}, a: {a}, b: {b})",
            words(&v.rows),
            words(&c),
            words(&v.ranges),
            words(&v.edges),
            lit(&v.bytes)
        ));
    }
}
