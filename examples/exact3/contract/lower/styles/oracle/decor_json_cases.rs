use super::scope_cases::pack;
use super::*;
use serde_json::{Map, Value, json};

fn sample(data: &[(&str, Vec<(StyleId, Expr)>)]) {
    let mut table = Map::new();
    let mut selected = vec![];
    for (name, rows) in data {
        let mut bytes = vec![];
        let mut values = vec![];
        for (id, value) in rows {
            pack(&mut bytes, *id, value);
            let literal = match value {
                Expr::Str(s, _) => json!(s),
                Expr::Number(n, _) => json!(n),
                _ => unreachable!(),
            };
            values.push(json!([*id as u16, literal]));
        }
        selected.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
        selected.extend(name.as_bytes());
        selected.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
        selected.extend(bytes);
        assert!(
            table
                .insert(name.to_string(), Value::Array(values))
                .is_none()
        );
    }
    let text = Value::Object(table).to_string();
    emit(
        "decor_json",
        "",
        &selected,
        text.len() as u64,
        text.as_bytes(),
    );
}

pub fn run() {
    let span = Span::default();
    let word = |s: &str| (StyleId::TextColor, Expr::Str(s.into(), span));
    let number = |n: f64| (StyleId::TextShadow, Expr::Number(n, span));
    sample(&[]);
    sample(&[("", vec![])]);
    for s in [
        "",
        "red",
        "\0\u{1}\n\r\u{c}\t\u{8}",
        "a\"b\\é雪",
        "underline",
        "🦊",
        "a:b{}[]",
    ] {
        for n in [
            0.,
            -0.,
            1.,
            -4.25,
            1.0e-5,
            1.0e-7,
            1.0e20,
            1.0e21,
            f64::MAX,
            f64::MIN_POSITIVE,
            f64::from_bits(1),
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
        ] {
            sample(&[(s, vec![word(s), number(n)])]);
            sample(&[("a", vec![number(n)]), ("b", vec![]), ("é", vec![word(s)])]);
        }
    }
}
