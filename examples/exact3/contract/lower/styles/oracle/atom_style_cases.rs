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
