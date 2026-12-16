// Compiled as a child of the original private logs module.
#[test]
fn storage_vectors() {
    use serde_json::json;
    let mut vectors = Vec::new();
    let tests = include_str!("log_tests.rs");
    let mut names = vec![String::new(), "copied/foo%2F#é".into(), "%//".into()];
    for item in tests.split('"') {
        if item.starts_with("row-") && item.len() == 7 {
            names.push(item.into());
        }
    }
    let mut seed = 147_u32;
    for _ in 0..16 {
        let mut unit = String::new();
        for _ in 0..(seed % 31) {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            unit.push(['%', '/', 'λ', '0', 'z'][(seed >> 8) as usize % 5]);
        }
        names.push(unit);
    }
    for name in names {
        let command = Command { units: vec![name.clone(), "second".into()], ..Command::default() };
        vectors.push(json!(["name",1,name,filename(&command)]));
    }
    for check in WORKSPACE {
        let command = Command { command: check.into(), ..Command::default() };
        vectors.push(json!(["name",0,check,filename(&command)]));
    }
    for status in ["failed","timed-out","passed","skipped","awaited","", "failed!"] {
        let command = Command { status: status.into(), ..Command::default() };
        vectors.push(json!(["status",status,failed(&command)]));
    }
    fs::write(std::env::var("STORAGE_VECTORS").unwrap(),serde_json::to_vec_pretty(&vectors).unwrap()).unwrap();
}
