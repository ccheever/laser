// Exercise the original declaration method. The paint service records
// requests and returns supplied states, independent of the form decoder.
use super::*;
use contract_syntax::{File, StyleDecl};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

mod style {
    use super::*;
    #[derive(Default)]
    pub struct AtomStyle {
        pub paint: Vec<(&'static str, Vec<Value>)>,
    }
    impl AtomStyle {
        pub fn finish(&self, _: &str, row: &mut Map<String, Value>) -> Result<(), LowerError> {
            row.insert("finished".into(), json!(true));
            Ok(())
        }
    }
}

#[derive(Default)]
struct Lowerer<'a> {
    atoms: BTreeMap<String, Declared>,
    states: &'a [&'static str],
    service: Vec<String>,
    calls: Vec<Span>,
}
impl Lowerer<'_> {
    fn atom_style_row(
        &mut self,
        _: &str,
        attr: &Attr,
        style: &mut style::AtomStyle,
    ) -> Result<(), LowerError> {
        self.service.push(attr.name.clone());
        self.calls.push(attr.span);
        style.paint = self.states.iter().map(|&s| (s, vec![json!(1)])).collect();
        Ok(())
    }
}
include!("atom_form_body.rs");

fn sample(
    name: &str,
    phase: u8,
    prior: u8,
    key: &str,
    literal: bool,
    text: &str,
    states: &[&'static str],
) {
    let span = Span::point(2, 4);
    let at = Span::point(3, 5);
    let attr = |key: &str, text: &str, literal: bool| Attr {
        name: key.into(),
        value: if literal {
            Expr::Str(text.into(), at)
        } else {
            Expr::Ident(text.into(), at)
        },
        span: at,
        written: true,
    };
    let mut lower = Lowerer {
        states,
        ..Default::default()
    };
    let mut attrs = vec![];
    if prior == 1 {
        attrs.push(attr("link", "relative", true));
    }
    if prior == 2 {
        attrs.push(attr("prefix", "@", true));
    }
    if phase == 0 {
        attrs.push(attr(key, text, literal));
        if prior == 0 && !matches!(key, "link" | "prefix") {
            attrs.push(attr("link", "x:", true));
        }
    }
    if phase == 2 {
        attrs.push(attr("color", "red", true));
    }
    let mut input = vec![phase, prior, u8::from(literal), key.len() as u8];
    input.extend(key.as_bytes());
    if phase == 2 {
        for s in states {
            input.extend((s.len() as u32).to_le_bytes());
            input.extend(s.as_bytes());
        }
    } else {
        input.extend(text.as_bytes());
    }
    let mut file = File::default();
    file.atoms.push(StyleDecl {
        name: name.into(),
        attrs,
        span,
        params: vec![],
        base: None,
        reduced_motion: vec![],
    });
    if phase == 4 {
        lower.declare_atoms(&file).unwrap();
    }
    let mut data = vec![];
    let op = match lower.declare_atoms(&file) {
        Err(e) => {
            assert_eq!(e.span, if phase == 0 { at } else { span });
            data.extend(format!("{}\0{}", e.id, e.message).as_bytes());
            8
        }
        Ok(()) => {
            let item = &lower.atoms[name];
            assert_eq!(item.row["finished"], true);
            match phase {
                0 if !lower.service.is_empty() => {
                    assert_eq!(lower.service, [key]);
                    4
                }
                0 => {
                    data.extend(item.row[key].as_str().unwrap().as_bytes());
                    match key {
                        "link" => 1,
                        "prefix" => 2,
                        "role" => 3,
                        _ => unreachable!(),
                    }
                }
                1 => 5,
                2 if item.paint.len() != states.len() => {
                    assert_eq!(item.paint.len(), states.len() + 1);
                    assert_eq!(item.paint[0], ("", vec![]));
                    6
                }
                2 | 3 => 7,
                _ => unreachable!(),
            }
        }
    };
    emit("atom_form", name, &input, op, &data);
}

pub fn run() {
    declarations();
    for name in ["mention", "été\0星"] {
        for prior in 0..=2 {
            for (key, values) in [
                (
                    "link",
                    &[
                        "",
                        "https:",
                        "RELATIVE",
                        "relative",
                        "T3-cItAtIoN:",
                        "0x:",
                        "Z+.-:",
                        "x:y",
                        "界:",
                    ][..],
                ),
                (
                    "prefix",
                    &[
                        "",
                        "#",
                        "界",
                        "a\0b",
                        "a\t",
                        "a\u{85}",
                        "a\u{2003}",
                        "a\u{3000}",
                        "a\u{200b}",
                        "a\"b",
                    ],
                ),
                ("role", &["", "button", "link", "Link", "button "]),
                ("active:fill", &["blue"]),
                ("Link", &["X:"]),
            ] {
                for &value in values {
                    for literal in [true, false] {
                        sample(name, 0, prior, key, literal, value, &[]);
                    }
                }
            }
            sample(name, 1, prior, "", false, "", &[]);
        }
        for states in [&[][..], &[""], &["hover"], &["hover", ""], &["", "focus"]] {
            sample(name, 2, 1, "", false, "", states);
        }
        for phase in [3, 4] {
            sample(name, phase, 2, "", false, "", &[]);
        }
    }
}

fn counted(out: &mut Vec<u8>, value: &str) {
    out.extend(u32::try_from(value.len()).unwrap().to_le_bytes());
    out.extend(value.as_bytes());
}

pub(super) fn declaration(name: &str, attrs: &[(&str, Option<&str>)]) -> (Vec<u8>, u64, Vec<u8>) {
    let mut fields = Vec::new();
    let mut file = File::default();
    let span = Span::point(2, 1);
    file.atoms.push(StyleDecl {
        name: name.into(),
        attrs: attrs.iter().enumerate().map(|(i, &(key, text))| {
            let at = Span::point(3 + i as u32, 1);
            counted(&mut fields, key);
            fields.push(text.is_some() as u8);
            counted(&mut fields, text.unwrap_or_default());
            Attr {
                name: key.into(),
                value: match text {
                    Some(s) => Expr::Str(s.into(), at),
                    None => Expr::Ident("variable".into(), at),
                },
                span: at,
                written: true,
            }
        }).collect(),
        span,
        params: vec![],
        base: None,
        reduced_motion: vec![],
    });
    let position = |at: Span| {
        let attrs = &file.atoms[0].attrs;
        if at == span {
            u8::try_from(attrs.len()).unwrap()
        } else {
            u8::try_from(attrs.iter().position(|a| a.span == at).unwrap()).unwrap()
        }
    };
    let mut lower = Lowerer::default();
    let result = lower.declare_atoms(&file);
    let mut expected = vec![u8::try_from(lower.calls.len()).unwrap()];
    expected.extend(lower.calls.iter().copied().map(position));
    match result {
        Err(error) => {
            expected.push(position(error.span));
            expected.extend(format!("{}\0{}", error.id, error.message).as_bytes());
            (fields, 8, expected)
        }
        Ok(()) => {
            expected.push(position(span));
            let row = &lower.atoms[name].row;
            let (kind, form) = match row.get("link") {
                Some(link) => (1, link),
                None => (2, &row["prefix"]),
            };
            expected.push(kind);
            counted(&mut expected, form.as_str().unwrap());
            expected.extend(row.get("role").and_then(Value::as_str).unwrap_or_default().as_bytes());
            (fields, 5, expected)
        }
    }
}

fn declarations() {
    let cases = [
        ("link", Some("Https:")),
        ("prefix", Some("🔥")),
        ("role", Some("link")),
        ("role", Some("button")),
        ("color", Some("red")),
        ("hover", None),
        ("link", Some("bad")),
        ("prefix", None),
        ("role", Some("bad")),
    ];
    for a in cases {
        for b in cases {
            for c in cases {
                let name = "星\0x";
                let (input, code, data) = declaration(name, &[a,b,c]);
                emit("atom_declare", name, &input, code, &data);
            }
        }
    }
    let (input, code, data) = declaration("empty", &[]);
    emit("atom_declare", "empty", &input, code, &data);
}
