use exact_loop::defects::{Defect, Table, TABLE};
use serde_json::json;
use std::path::Path;

fn emit(d: &Defect) {
    println!(
        "{}",
        json!([
            d.unit,
            d.seed,
            d.expect,
            d.awaited,
            d.active(),
            d.misshapen(),
            d.witness_prefix()
        ])
    );
}

fn main() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join(TABLE);
    let table: Table = toml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    for row in &table.defect {
        emit(row);
    }
    let parts = [
        "", " ", "\r", "a\n", "X", "\u{85}", "\u{2028}", "☃", "\u{3000}", "\u{200b}", "x\ry",
    ];
    let mut x = 31u32;
    let mut next = || {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        parts[x as usize % parts.len()].to_owned()
    };
    for i in 0..96 {
        emit(&Defect {
            id: String::new(),
            class: String::new(),
            platform: String::new(),
            unit: next(),
            seed: next(),
            expect: next(),
            awaited: (i % 2 == 0).then(&mut next),
        });
    }
}
