#[test]
fn receipt_vectors() {
    use crate::receipt::component;
    use std::collections::BTreeSet;
    let mut inputs = BTreeSet::new();
    for file in ["controls", "receipts", "key_compatibility", "receipt_audit"] {
        let source = std::fs::read_to_string(format!("src/tests/{file}.rs")).unwrap();
        for tail in source.split("check = ").skip(1) {
            let tail = tail.trim_start_matches('\\');
            let quote = tail.chars().next().unwrap();
            if matches!(quote, '\'' | '"') {
                let s = tail[1..].split(quote).next().unwrap().trim_end_matches('\\');
                if !s.contains('{') { inputs.insert(s.to_string()); }
            }
        }
    }
    let mut seed = 1709u32;
    for n in [0, 1, 47, 48, 55, 56, 63, 64, 120] {
        inputs.insert((0..n).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (32 + seed % 91) as u8 as char
        }).collect::<String>());
    }
    inputs.insert("🦀\0\n".into());
    let rows: Vec<_> = inputs.iter().map(|s| (s, component(s))).collect();
    std::fs::write(std::env::var("LO_RECEIPT_ROWS").unwrap(), serde_json::to_vec_pretty(&rows).unwrap()).unwrap();
}
