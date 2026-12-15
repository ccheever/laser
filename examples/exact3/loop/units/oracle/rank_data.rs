type LoCases = Vec<(String, u64)>;

fn lo_packed(cases: &[(String, u64)]) -> (Vec<u64>, Vec<u8>) {
    let mut rows = Vec::with_capacity(cases.len() * 2);
    let mut text = Vec::new();
    for (name, cost) in cases {
        rows.push((text.len() as u64) << 32 | name.len() as u64);
        rows.push(*cost);
        text.extend_from_slice(name.as_bytes());
    }
    (rows, text)
}
