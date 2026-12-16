use contract::{Manifest, native};
use serde_json::{Value, json};

fn platform_cases() {
    let source = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/it/dataset.rs"));
    let mut cases: Vec<Vec<String>> = vec![];
    for line in source.lines() {
        if let Some((_, raw)) = line.split_once("r#\",\"hatches\":") {
            let table: Value = serde_json::from_str(raw.split("\"#").next().unwrap()).unwrap();
            if let Some(map) = table.as_object() {
                for row in map.values().filter_map(Value::as_array) {
                    cases.push(row.iter().filter_map(Value::as_str).map(String::from).collect());
                }
            }
        }
    }
    assert!(cases.len() >= 3);
    for name in native::HATCH_PLATFORMS {
        cases.push(vec![name.into()]);
        cases.push(vec![name.into(), name.into()]);
        cases.push(vec![name[1..].into()]);
        cases.push(vec![format!("{name} ")]);
    }
    let mut seed = 713u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push(native::HATCH_PLATFORMS.iter().enumerate()
            .filter(|(i,_)| seed & (1 << i) != 0).map(|(_,s)| s.to_string()).collect());
    }
    for names in cases {
        let mut prior = 0;
        for i in 0..names.len() {
            let manifest = Manifest { json: json!({"hatches":{"dot":&names[..=i]}}), ..Default::default() };
            let answer = match native::hatch_rows(&manifest) {
                Ok(rows) => rows[0].1,
                Err(e) if e.contains("twice") => 128,
                Err(e) if e.contains("not a platform") => 256,
                Err(e) => panic!("{e}"),
            };
            println!("{}\t{}\t{}", prior, names[i], answer);
            if answer >= 128 { break; }
            prior = answer;
        }
    }
}
fn main() {
    platform_cases();
}
