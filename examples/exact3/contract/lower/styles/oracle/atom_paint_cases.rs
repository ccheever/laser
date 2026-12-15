use super::*;
use serde_json::{json, Map, Value};

fn put(input: &mut Vec<u8>, text: &str) {
    input.extend((text.len() as u32).to_le_bytes());
    input.extend(text.as_bytes());
}
pub fn run() {
    for name in [
        "mention",
        "X\0Y",
        "étoile",
        "x:hover",
        "x:checked",
        "a-",
        "★",
        "",
    ] {
        for reverse in [false, true] {
            for count in 0..=7 {
                let mut input = vec![];
                let mut table = Map::new();
                let mut rows = [
                    (name, 2),
                    ("x", 1),
                    (name, 0),
                    ("x", 2),
                    ("x", 0),
                    (name, 1),
                    (name, 2),
                ];
                if reverse {
                    rows.reverse();
                }
                for (i, &(s, tag)) in rows[..count].iter().enumerate() {
                    let state = ["", "hover", "checked"][tag as usize];
                    let key = if state.is_empty() {
                        s.to_string()
                    } else {
                        format!("{s}:{state}")
                    };
                    put(&mut input, s);
                    input.push(tag);
                    let mut literal = vec![];
                    let body = if i % 3 == 0 {
                        json!([])
                    } else if i % 3 == 1 {
                        literal.extend([75, 1]);
                        put(&mut literal, s);
                        json!([[75, s]])
                    } else {
                        literal.extend([227, 2]);
                        let v = -(i as f64);
                        literal.extend(v.to_le_bytes());
                        json!([[227, v]])
                    };
                    input.extend((literal.len() as u32).to_le_bytes());
                    input.extend(literal);
                    table.insert(key, body);
                }
                emit(
                    "atom_paint",
                    "",
                    &input,
                    1,
                    Value::Object(table).to_string().as_bytes(),
                );
            }
        }
    }
}
