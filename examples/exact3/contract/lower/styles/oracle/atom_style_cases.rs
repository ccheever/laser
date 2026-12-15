use super::*;
use std::cell::RefCell;
enum Ty {
    String,
}
#[derive(Default)]
struct Scope;
struct Lowerer<'a> {
    probe: RefCell<Option<(String, Vec<u16>, String)>>,
    tag: &'a str,
}
impl Lowerer<'_> {
    fn check_style(
        &self,
        attr: &Attr,
        ids: &[StyleId],
        _: &Ty,
        _: &[()],
        _: &Scope,
    ) -> Result<(), LowerError> {
        let Expr::Str(text, _) = &attr.value else {
            panic!()
        };
        assert!(self
            .probe
            .borrow_mut()
            .replace((
                attr.name.clone(),
                ids.iter().map(|id| *id as u16).collect(),
                text.clone()
            ))
            .is_none());
        if self.tag == "reject" {
            return err("fixture-color", "refusal", attr.span);
        }
        Ok(())
    }
}
include!("atom_style_body.rs");

fn sample(key: &str, text: &str, literal: bool) {
    let name = "étoile";
    let span = Span::point(2, 7);
    let attr = Attr {
        name: key.into(),
        span,
        written: true,
        value: if literal {
            Expr::Str(text.into(), span)
        } else {
            Expr::Ident(text.into(), span)
        },
    };
    let lower = Lowerer {
        probe: RefCell::new(None),
        tag: name,
    };
    let mut style = AtomStyle::default();
    let result = lower.atom_style_row(name, &attr, &mut style);
    let mut plan = [0u64; 10];
    let mut body = String::new();
    let mut op = 1;
    if let Some((state, rows)) = style.paint.first() {
        assert_eq!(style.paint.len(), 1);
        plan[0] = match *state {
            "" => 0,
            "hover" => 1,
            "checked" => 2,
            _ => unreachable!(),
        };
        if result.is_err() {
            assert!(rows.is_empty());
            plan[9] = 1;
        }
        for row in rows {
            let id = row[0].as_u64().unwrap();
            if let Some(value) = row[1].as_str() {
                if plan[3] == 0 {
                    plan[2] = id;
                    body = value.into();
                }
                assert_eq!(value, body);
                assert_eq!(id, plan[2] + plan[3]);
                plan[3] += 1;
            } else {
                assert_eq!(plan[4], 0);
                plan[4] = id;
                plan[5] = row[1].as_f64().unwrap().to_bits();
            }
        }
    }
    if let Some((property, ids, value)) = lower.probe.into_inner() {
        assert_eq!(body, value);
        assert!(key.ends_with(&property));
        plan[1] = (key.len() - property.len()) as u64;
        assert_eq!(
            ids,
            (plan[2]..plan[2] + plan[3])
                .map(|id| id as u16)
                .collect::<Vec<_>>()
        );
        op = 2;
    }
    for (i, s) in [style.padding, style.icon_size, style.gap]
        .into_iter()
        .enumerate()
    {
        if let Some(value) = s {
            assert!(body.is_empty());
            plan[6] = 1 + i as u64;
            body = value;
        }
    }
    if let Some((width, source)) = style.border_width {
        assert_eq!(source, span);
        plan[6] = 4;
        plan[8] = 1;
        plan[5] = width.to_bits();
    }
    if let Some((solid, source)) = style.border_style {
        assert_eq!(source, span);
        // A shorthand clears any previous width, even if it supplies none.
        let mut previous = AtomStyle {
            border_width: Some((13.0, Span::default())),
            ..Default::default()
        };
        let check = Lowerer {
            probe: RefCell::new(None),
            tag: name,
        };
        check.atom_style_row(name, &attr, &mut previous).unwrap();
        plan[6] = if previous.border_width == style.border_width {
            6
        } else {
            5
        };
        plan[7] = u64::from(solid);
    }
    if let Err(e) = result {
        assert_eq!(e.span, span);
        op = 3;
        body = format!("{}\0{}", e.id, e.message);
    }
    let mut input = vec![u8::from(literal)];
    input.extend(text.as_bytes());
    let mut data = vec![u8::from(!style.paint.is_empty())];
    for field in plan {
        data.extend(field.to_le_bytes());
    }
    data.extend(body.as_bytes());
    emit("atom_style", key, &input, op, &data);
}

pub fn run() {
    let lines = &[
        "",
        "solid",
        "none",
        "red",
        "2px",
        "none 1px",
        "0 solid",
        "none red",
        "1px solid red",
        "solid -2px",
        "solid red -3px",
        "red thin solid",
        "solid solid",
        "solid 1px 2px",
        "none none",
        "blue green",
        "solid thick rgb(0 1 2)",
        "1px solid red blue",
        "solid\u{3000}#abc",
        "medium solid",
        "solid 1px 2px red",
        "solid\u{85}blue",
    ];
    let sizes = &[
        "", "0", "0px", "-0px", "1px", " -2px ", "0.25em", "-1em", "0.2rem", "1e-8px", "1e-99em",
        "NaNpx", "infpx", "thin", "medium", "thick",
    ];
    for (key, values) in [
        ("color", &["red", "  #abc\u{85}", "rgb(0 1 2)", ""][..]),
        ("background-color", &["red", "blue  "]),
        ("border-color", &["black", "red"]),
        (
            "text-decoration-line",
            &["underline", "none", "double", " underline "],
        ),
        ("outline", lines),
        ("border", lines),
        ("outline-offset", sizes),
        ("border-radius", sizes),
        ("padding-inline", sizes),
        ("-exact-icon-size", sizes),
        ("gap", sizes),
        ("border-width", sizes),
        ("border-style", &["solid", "none", "dashed", " solid\t"]),
        ("outline-width", &["1px"]),
        ("outline-color", &["red"]),
        ("outline-style", &["solid"]),
        ("unknown", &["?"]),
        ("::placeholder color", &["red"]),
        ("x\0y", &[""]),
    ] {
        for prefix in ["", ":hover ", ":checked ", ":disabled ", ":not-a-state "] {
            let attr = format!("{prefix}{key}");
            sample(&attr, "id", false);
            for &value in values {
                sample(&attr, value, true);
            }
        }
    }
}

fn store(rows: &[(&str, &str)], refuse: bool) {
    let name = "mention";
    let lower = Lowerer {
        probe: RefCell::new(None),
        tag: if refuse { "reject" } else { "accept" },
    };
    let mut style = AtomStyle::default();
    let mut spans = vec![];
    let mut input = vec![u8::from(refuse)];
    let mut status = 1;
    for &(key, value) in rows {
        let span = Span::point(2, spans.len() as u32 + 1);
        spans.push(span);
        input.extend([key.len() as u8, value.len() as u8]);
        input.extend(key.as_bytes());
        input.extend(value.as_bytes());
        let attr = Attr {
            name: key.into(),
            span,
            written: true,
            value: Expr::Str(value.into(), span),
        };
        lower.probe.borrow_mut().take();
        if let Err(e) = lower.atom_style_row(name, &attr, &mut style) {
            assert_eq!(e.span, span);
            status = if e.id == "fixture-color" { 2 } else { 3 };
            break;
        }
    }
    let mut output = vec![style.paint.len() as u8];
    for (state, list) in &style.paint {
        output.push(match *state {
            "" => 0,
            "hover" => 1,
            "checked" => 2,
            _ => unreachable!(),
        });
        let mut bytes = vec![];
        for row in list {
            bytes.push(u8::try_from(row[0].as_u64().unwrap()).unwrap());
            if let Some(text) = row[1].as_str() {
                bytes.push(1);
                bytes.extend((text.len() as u32).to_le_bytes());
                bytes.extend(text.as_bytes());
            } else {
                bytes.push(2);
                bytes.extend(row[1].as_f64().unwrap().to_le_bytes());
            }
        }
        output.extend((bytes.len() as u32).to_le_bytes());
        output.extend(bytes);
    }
    let mut result = Map::new();
    if let Err(e) = style.finish(name, &mut result) {
        output.push(2);
        output.push(spans.iter().position(|s| *s == e.span).unwrap() as u8);
        output.extend(format!("{}\0{}", e.id, e.message).as_bytes());
    } else {
        output.push(1);
        for key in ["padding", "iconSize", "gap"] {
            let text = result.get(key).and_then(|v| v.as_str()).unwrap_or_default();
            output.push(text.len() as u8);
            output.extend(text.as_bytes());
        }
        if let Some(width) = result.get("border") {
            output.extend(width.as_f64().unwrap().to_le_bytes());
        }
    }
    emit("atom_store", name, &input, status, &output);
}

pub fn store_cases() {
    let samples: &[&[(&str, &str)]] = &[
        &[],
        &[
            ("padding-inline", "2px"),
            ("gap", "0.25em"),
            ("-exact-icon-size", "1em"),
            ("padding-inline", "4px"),
        ],
        &[
            ("gap", "3px"),
            ("gap", "1em"),
            ("-exact-icon-size", "0"),
            ("-exact-icon-size", "8px"),
        ],
        &[("border-width", "9px"), ("border", "solid")],
        &[
            ("border-width", "1px"),
            ("border-width", "3px"),
            ("color", "red"),
        ],
        &[("border-width", "thick"), ("border-style", "solid")],
        &[
            ("border-style", "solid"),
            ("border-width", "2px"),
            ("border-style", "none"),
        ],
        &[
            ("border", "2px solid red"),
            ("border-width", "thin"),
            ("border-color", "black"),
        ],
        &[
            ("border", "none"),
            ("border", "solid blue"),
            ("border-width", "medium"),
        ],
        &[
            ("outline", "red solid 2px"),
            ("outline-offset", "-2px"),
            ("outline", "none"),
        ],
        &[("outline", "rgb(1 2 3) solid"), (":hover color", "red")],
        &[(":hover outline", "solid -1px")],
        &[(":checked outline", "blue")],
        &[
            (":checked outline", "none"),
            (":hover color", "é"),
            ("background-color", "red"),
            (":checked color", "blue"),
            (":hover outline-offset", "4px"),
        ],
        &[
            ("border-radius", "4px"),
            ("color", "red"),
            ("border-color", "white"),
            ("color", "black"),
        ],
        &[
            ("text-decoration-line", "underline"),
            (":hover border-color", "red"),
            ("outline", "solid"),
        ],
        &[("color", ""), ("color", "x\0y"), ("border-radius", "-0px")],
        &[("gap", "0"), (":checked gap", "1px")],
        &[(":hover outline", "solid 1px red")],
        &[
            ("color", "red"),
            ("border", "0 solid blue"),
            ("color", "blue"),
        ],
    ];
    for refuse in [false, true] {
        for rows in samples {
            for length in 0..=rows.len() {
                store(&rows[..length], refuse);
            }
        }
    }
}
