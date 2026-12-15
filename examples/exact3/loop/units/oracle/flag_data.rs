fn lo_kind(s: &str) -> u32 {
    match s {
        "Cargo" => 0,
        "harness" => 1,
        "Bun" => 2,
        _ => panic!("unsupported flag domain"),
    }
}

fn lo_arguments(words: &[&str]) -> (Vec<u64>, Vec<u8>) {
    let mut keys = Vec::new();
    let mut bytes = Vec::new();
    for w in words {
        keys.push((bytes.len() as u64) << 32 | w.len() as u64);
        bytes.extend_from_slice(w.as_bytes());
    }
    (keys, bytes)
}
