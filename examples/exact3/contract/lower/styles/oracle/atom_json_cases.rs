use super::*;
use serde_json::{json, Map, Value};
include!("atom_json_input.rs");

pub fn run() {
    for bits in 0u32..64 {
        for width in [0.0, -0.0, 1.0, 2.75, 1e-10, f64::MAX] {
            let mut selected = vec![];
            let mut rows = vec![];
            for index in 0..=u32::from(bits & 1 != 0) {
                let mut row = Map::new();
                let name = if index == 0 { "É\0★\"\t" } else { "mention" };
                row.insert("name".into(), json!(name));
                if (bits & 2 == 0) == (index == 0) {
                    row.insert("link".into(), json!("relative"));
                } else {
                    row.insert("prefix".into(), json!("💠\\"));
                }
                if bits & 4 != 0 {
                    row.insert("border".into(), json!(width));
                }
                if bits & 8 != 0 {
                    row.insert("gap".into(), json!("0.3em"));
                }
                if bits & 16 != 0 {
                    row.insert("iconSize".into(), json!("12px"));
                }
                if bits & 32 != 0 {
                    row.insert("padding".into(), json!("4px"));
                }
                if bits % 3 != 0 {
                    row.insert("role".into(), json!("button"));
                }
                atom_projection(&mut selected, &row, name);
                rows.push(Value::Object(row));
            }
            emit(
                "atom_json",
                "",
                &selected,
                1,
                Value::Array(rows).to_string().as_bytes(),
            );
        }
    }
    emit("atom_json", "", &[], 1, b"[]");
}
