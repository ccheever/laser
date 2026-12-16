use crate::svg::*;
use contract_syntax::{Attr, Expr, Span};
use serde_json::json;
fn outcome(value: Result<(), crate::LowerError>) -> (&'static str, String) {
    match value {
        Ok(()) => ("", String::new()),
        Err(e) => (e.id, e.message),
    }
}

#[test]
fn tags() {
    let at = Span::default();
    for parent in [
        "svg",
        "g",
        "text",
        "tspan",
        "defs",
        "pattern",
        "mask",
        "clipPath",
        "linearGradient",
        "radialGradient",
        "filter",
        "feMerge",
        "feComponentTransfer",
        "feDiffuseLighting",
        "feSpecularLighting",
        "other",
    ] {
        for tag in [
            "svg",
            "text",
            "path",
            "tspan",
            "stop",
            "foreignObject",
            "feMergeNode",
            "feFuncR",
            "feFunc",
            "feFlood",
            "feSpotLight",
            "Light",
            "bogus",
        ] {
            let (_, message) = outcome(check_svg_content(tag, true, Some(parent), at));
            println!("VECTOR {}", json!(["content", tag, true, parent, message]));
        }
    }
    for tag in [
        "textPath",
        "feImage",
        "hatch",
        "hatchpath",
        "mesh",
        "meshgradient",
        "solidcolor",
        "animate",
        "animateTransform",
        "animateMotion",
        "set",
        "x",
        "svg",
        "text",
        "circle",
        "button",
    ] {
        let value = refused_tag(tag);
        println!("VECTOR {}", json!(["refused", tag, value]));
        for inside in [true, false] {
            let (_, message) = outcome(check_svg_content(tag, inside, None, at));
            println!("VECTOR {}", json!(["content", tag, inside, null, message]));
        }
    }
}

#[test]
fn attrs() {
    let at = Span::default();
    let words="x y x1 y1 x2 y2 textX textY textDx textDy cx cy r rx ry width height feScale type markerWidth markerHeight markerUnits refX refY orient clip-path mix-blend-mode isolation rotate press change click animation overflow href stroke offset gradientUnits stop-color patternUnits maskUnits clipPathUnits pathLength d points viewBox filterUnits primitiveUnits vector-effect result id -invalid resize outline list-style listStyle input close pause fx";
    for name in words.split_whitespace() {
        println!("VECTOR {}", json!(["only", name, svg_only_prop(name)]));
        let text = if name == "clip-path" { "  url(#test)" } else { "1" };
        let mut values = vec![Expr::Str(text.into(), at)];
        // The handler refusal depends on the value's kind: an identifier
        // or call makes `resize` a handler. Other kinds stay opaque.
        if "press change click input close pause resize outline list-style listStyle x clip-path stroke width"
            .split(' ')
            .any(|n| n == name)
        {
            values.extend([
                Expr::Ident("go".into(), at),
                Expr::Call("go".into(), vec![], at),
                Expr::Number(1.0, at),
                Expr::None(at),
                Expr::Str("none".into(), at),
            ]);
        }
        for value in values {
            let literal = if let Expr::Str(t, _) = &value { t.clone() } else { String::new() };
            let kind = value_kind(&value);
            let a = Attr {
                name: name.into(),
                span: at,
                value,
                written: true,
            };
            // A module tag (`acme-map`) keeps a name the module may own;
            // an HTML tag inside an SVG stays a box.
            for (tag, inside) in [
                ("svg", true), ("text", true), ("feFlood", true), ("rect", true), ("marker", true),
                ("line", true), ("defs", true), ("box", false), ("Widget", false), ("box", true),
                ("acme-map", false), ("acme-map", true),
            ] {
                let mut calls = 0;
                let seen = std::cell::Cell::new(false);
                let (id, msg) = outcome(crate::svg::graphics_attribute(tag, inside, &a, &|_| {
                    seen.set(true);
                    Ok(())
                }));
                if seen.get() {
                    calls += 1
                }
                println!(
                    "VECTOR {}",
                    json!(["attr", tag, inside, name, kind, literal, id, msg, calls])
                );
            }
        }
    }
}

#[test]
fn lengths() {
    for name in ["x1", "refX", "refY", "dx"] {
        for t in [
            "",
            // Letter boundaries: `@` `[` `` ` `` `{` sit beside A, Z, a, z.
            "1A", "1Z", "1a", "1z", "1@", "1[", "1`", "1{", "1pZ", "Z1",
            "50%",
            "1 PX",
            "1px",
            "7in 2cm,3mm 1pt 1pc",
            "em",
            "2rem",
            "x",
            "calc(5px)",
            "a x-Func (1)",
            "(",
            "a\0b",
            "2e\0",
            "aE\0",
            "\0e\0",
            "c\0",
            "\0X",
            "\0p\0",
            "\0q",
            "\0\0",
            "top",
            "left",
            "bottom",
            "center",
            "right",
            "  center\0",
            "x\0",
            "en\0",
            "cen\0",
            "\0ter",
            "\0en\0",
            "20px,3ex",
            "2\t7vw",
            "\u{2003}left\u{2003}",
            // A keyword piece beside unknown text keeps an open completion.
            "\0tom",
            "bot\0",
            "\0ttom",
            "botto\0",
            "\0ft",
            "\0igh",
            "\0op",
            "lef\0",
            "\0enter\0",
            "\0tom,1px",
            "\0x",
            // Commas separate fragments: each side is checked alone.
            "1em,2px",
            "2px,1em",
            "1Q,2px",
            "lef,1",
            "LEFT",
            "1px;2em",
            "1em;2px",
        ] {
            let (_, msg) = outcome(crate::svg::graphics_length(name, t));
            println!("VECTOR {}", json!(["length", name, t, msg]));
        }
    }
}

#[test]
fn coercion() {
    for tag in [
        "g",
        "svg",
        "tspan",
        "text",
        "box",
        "feBlend",
        "fePointLight",
        "circle",
    ] {
        for inside in [true, false] {
            for names in [
                "",
                "x y z dx dy scale radius order",
                "textDy textX feScale feDx lightZ",
                "r refY height x1 feRadius",
                "other",
            ] {
                for v in [
                    Expr::Str("  -1.25 ".into(), Span::default()),
                    Expr::Number(1.25, Span::default()),
                    Expr::Ident("x".into(), Span::default()),
                    Expr::Str("1e999".into(), Span::default()),
                ] {
                    let attrs = names
                        .split_whitespace()
                        .enumerate()
                        .map(|(i, n)| Attr {
                            name: n.into(),
                            span: Span::at(u32::try_from(i).unwrap() + 1, 1, 2, 0),
                            written: true,
                            value: v.clone(),
                        })
                        .collect::<Vec<_>>();
                    let at = check_authored_names(tag, inside, &attrs)
                        .err()
                        .map(|e| (e.span.line, e.message));
                    let (text, words, nums) = project(&attrs);
                    let result = coerce_lengths(tag, inside, &attrs).map(|list| {
                        list.into_iter()
                            .enumerate()
                            .map(|(i, a)| {
                                assert_eq!(a.span, attrs[i].span);
                                let (action, s, bits) = if a.value == v {
                                    (0, String::new(), 0)
                                } else {
                                    match a.value {
                                        Expr::Number(n, _) => (1, String::new(), n.to_bits()),
                                        Expr::Str(s, _) => (2, s, 0),
                                        Expr::Template(parts, _) => {
                                            assert_eq!(
                                                parts,
                                                vec![contract_syntax::TemplatePart::Expr(
                                                    v.clone()
                                                )]
                                            );
                                            (3, String::new(), 0)
                                        }
                                        _ => panic!(),
                                    }
                                };
                                (
                                    if a.name == attrs[i].name {
                                        String::new()
                                    } else {
                                        a.name
                                    },
                                    action,
                                    s,
                                    bits,
                                )
                            })
                            .collect::<Vec<_>>()
                    });
                    println!(
                        "VECTOR {}",
                        json!(["coerce", tag, inside, text, words, nums, at, result])
                    );
                }
            }
        }
    }
}
