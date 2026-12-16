fn catalog_vectors() {
    let keys = [(7u32, 55u64), (3, 0), (7, 98), (0, 55)];
    for tag in [0, 3, 7, 8] {
        for fingerprint in [0, 55, 98, u64::MAX] {
            let mut b = vec![];
            for (t, f) in keys.into_iter().chain([(tag, fingerprint)]) {
                b.extend(t.to_le_bytes());
                b.extend(f.to_le_bytes());
            }
            b.push(keys.iter().position(|r| r.0 == tag).unwrap_or(keys.len()) as u8);
            b.push(
                keys.iter()
                    .position(|r| r.1 == fingerprint)
                    .unwrap_or(keys.len()) as u8,
            );
            vector("catalog", &b);
        }
    }
}
