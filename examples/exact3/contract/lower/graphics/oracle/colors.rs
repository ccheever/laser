include!("graphics_projection.rs");
use crate::symbols::{symbol_ink, tints};
use contract_syntax::StyleDecl;
use serde_json::json;

const BASE: &str = "-exact-tint-color";
const STATE: &str = ":disabled -exact-tint-color";
fn loc(i: u32) -> Span {
    Span::at(10 + i, 2, 3, 7)
}
fn attr(name: &str, i: u32, written: bool) -> Attr {
    Attr {
        name: name.into(),
        span: loc(i),
        written,
        value: Expr::Str(format!("red{i}"), loc(i)),
    }
}
fn icon(s: &str) -> Expr {
    Expr::Str(s.into(), loc(0))
}
fn sources() -> Vec<Expr> {
    let a = icon("symbol:gear");
    let b = icon("file.png");
    let c = Expr::Ident("src".into(), loc(0));
    let mut list = vec![
        a.clone(),
        b.clone(),
        c.clone(),
        icon("symbol:"),
        icon("symbol"),
    ];
    for prefix in ["", "sym", "symbol:", "symbol:a", "https://", "symbolx"] {
        list.push(Expr::Template(
            vec![
                TemplatePart::Text(prefix.into()),
                TemplatePart::Expr(c.clone()),
            ],
            loc(1),
        ));
    }
    list.push(Expr::Template(vec![TemplatePart::Expr(a.clone())], loc(1)));
    for (l, r) in [(&a, &b), (&b, &a), (&a, &a), (&b, &b)] {
        list.push(Expr::Ternary(
            Box::new(c.clone()),
            Box::new(l.clone()),
            Box::new(r.clone()),
            loc(3),
        ));
    }
    list
}

#[test]
fn ink() {
    let mut seed = 1035u32;
    let mut lists = vec![
        vec![],
        vec![attr("color", 1, false)],
        vec![attr(BASE, 1, false), attr("color", 2, true)],
        vec![
            attr(STATE, 1, true),
            attr(BASE, 2, true),
            attr(STATE, 3, false),
            attr(BASE, 4, false),
        ],
    ];
    for _ in 0..24 {
        let mut list = vec![];
        for i in 0..6 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let name = [
                BASE,
                STATE,
                "color",
                ": -exact-tint-color",
                "disabled -exact-tint-color",
                ":x-exact-tint-color",
            ][(seed >> 12) as usize % 6];
            list.push(attr(name, i, seed & 4 == 0));
        }
        lists.push(list);
    }
    for s in sources() {
        for (i, attrs) in lists.iter().enumerate() {
            let tag = if i == 6 { "box" } else { "image" };
            let face = i == 7;
            let guard = i != 8;
            let mut g = Projection::default();
            g.expr(&s);
            g.attributes(attrs);
            let mut pairs = vec![];
            for a in symbol_ink(tag, std::slice::from_ref(&s), attrs, face, guard) {
                let id = attrs.iter().position(|v| a.span == v.span).unwrap();
                assert_eq!(a.written, attrs[id].written);
                let kind = match a.value {
                    Expr::Str(ref t, at) => {
                        assert_eq!(t, "currentcolor");
                        assert_eq!(at, a.span);
                        if a.name == BASE {
                            1
                        } else {
                            2
                        }
                    }
                    Expr::Ternary(..) => 3,
                    _ => panic!(),
                };
                pairs.extend([kind, id]);
            }
            println!(
                "VECTOR {}",
                json!(["ink", tag, g.text, g.e, g.rows, face, guard, pairs])
            );
        }
    }
}

fn image(i: u32, source: Expr, attrs: Vec<Attr>) -> Node {
    Node::Element {
        tag: "image".into(),
        positional: vec![source],
        attrs,
        children: vec![],
        span: loc(i),
        instance: 0,
    }
}
#[test]
fn warnings() {
    let mut class = attr("class", 1, true);
    class.value = Expr::Ident("Icon".into(), loc(1));
    for choice in 0..16 {
        let mut tint = attr(if choice & 1 != 0 { STATE } else { BASE }, 2, true);
        if choice & 2 != 0 {
            tint.value = icon("blue")
        }
        let mut attrs = vec![tint.clone()];
        if choice & 4 != 0 {
            attrs.push(attr(
                if choice & 1 != 0 {
                    ":disabled color"
                } else {
                    "color"
                },
                3,
                false,
            ))
        }
        let mut file = File::default();
        let mut rows = attrs.clone();
        if choice & 8 != 0 {
            file.styles.push(StyleDecl {
                name: "Icon".into(),
                base: None,
                params: vec![],
                attrs,
                reduced_motion: vec![],
                span: loc(20),
            });
            rows = vec![class.clone()];
        }
        for flags in 0..11 {
            let mut lowered = TextStyles::new();
            let mut button = super::element(
                "button",
                vec![super::branch(
                    1,
                    vec![image(14, icon("file"), rows.clone())],
                    vec![],
                )],
                15,
            );
            let span = button.span();
            if flags == 0 || flags == 4 {
                let Node::Element { attrs, .. } = &mut button else {
                    panic!()
                };
                let mut a = attr("appearance", 7, true);
                a.value = icon("none");
                attrs.push(a);
            }
            if flags >= 2 {
                for i in 0..2 {
                    let value = match (i, flags) {
                        (0, 2 | 3) => None,
                        (1, 3 | 4) => Some(true),
                        _ => Some(false),
                    };
                    lowered.insert(
                        (span, i, if flags == 5 { "other" } else { "button" }.into()),
                        Some(crate::warnings::TextStyle {
                            native: value,
                            font: None,
                            layout: vec![],
                            parent_horizontal_flex: None,
                        }),
                    );
                }
            }
            let mut nodes = vec![
                image(10, icon("raster"), rows.clone()),
                image(10, icon("symbol:gear"), rows.clone()),
                image(10, icon("symbol:more"), rows.clone()),
                button,
            ];
            if flags == 6 {
                nodes.reverse()
            }
            if flags == 7 {
                nodes = vec![image(12, icon("symbol:"), vec![])]
            }
            if flags == 8 {
                nodes.push(image(11, icon("symbol:gear"), vec![attr(BASE, 6, true)]))
            }
            // Only an image is warned: a box with the same source and rows is not.
            if flags == 9 {
                nodes.push(Node::Element {
                    tag: "box".into(),
                    positional: vec![icon("symbol:gear")],
                    attrs: rows.clone(),
                    children: vec![],
                    span: loc(13),
                    instance: 0,
                })
            }
            // Two buttons that differ only in their end column are two places:
            // the first is the platform's own, the second is drawn.
            if flags == 10 {
                let pair = |end: u32| Node::Element {
                    tag: "button".into(),
                    positional: vec![],
                    attrs: vec![],
                    children: vec![image(14, icon("symbol:gear"), rows.clone())],
                    span: Span::at(16, 1, end, 0),
                    instance: 0,
                };
                nodes = vec![pair(2), pair(3)];
                lowered = TextStyles::new();
                for (end, native) in [(2, true), (3, false)] {
                    lowered.insert(
                        (Span::at(16, 1, end, 0), 0, "button".into()),
                        Some(crate::warnings::TextStyle {
                            native: Some(native),
                            font: None,
                            layout: vec![],
                            parent_horizontal_flex: None,
                        }),
                    );
                }
            }
            let mut g = Projection::default();
            g.inputs(&nodes, &file, &lowered);
            let mut found = vec![];
            tints(&nodes, &file, &lowered, &mut found);
            let mut msg = String::new();
            let mut answer = vec![];
            for w in found {
                assert_eq!(w.id, "lower-symbol-tint");
                answer.extend(span_words(w.span));
                answer.push(u32::try_from(msg.len()).unwrap());
                msg.push_str(&w.message);
                answer.push(u32::try_from(msg.len()).unwrap());
            }
            println!(
                "VECTOR {}",
                json!(["tint", g.text, g.e, g.rows, g.nodes, g.styles, g.made, answer, msg])
            );
        }
    }
}
fn span_words(s: Span) -> [u32; 4] {
    span(s)
}
