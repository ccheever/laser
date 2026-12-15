use exact_core::vm::Admission;
pub fn collect() {
    let mut a = Admission::default();
    let mut data = Vec::new();
    let keys = ["a", "aa", "z", "é", "", "abc", "a\0", "α", "中", "b"];
    for i in 0..96usize {
        let k = keys[i * 7 % keys.len()];
        let count = i % 5 + i % 3;
        let supported = i % 4 < 2;
        a.count(k.to_string(), count, supported);
        data.extend([
            k.len() as u8,
            count as u8,
            supported as u8,
            a.used.len() as u8,
            a.missing.len() as u8,
            a.require_supported().is_ok() as u8,
        ]);
        data.extend(k.as_bytes());
        for (key, n) in &a.used {
            data.extend([
                key.len() as u8,
                *n as u8,
                a.missing.get(key).copied().unwrap_or_default() as u8,
            ]);
            data.extend(key.as_bytes());
        }
    }
    std::fs::write("admission.bin", data).unwrap();
}
