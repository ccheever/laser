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

fn charge_vectors() {
    let top = u64::MAX;
    for (a, b) in [
        (0u64, 0u64),
        (17, 55),
        (top, 0),
        (top, 1),
        (top - 7, 0),
        (top - 14, 0),
        (top - 15, 0),
        (top - 30, 17),
    ] {
        for tagged in [false, true] {
            let mut bytes = a.to_le_bytes().to_vec();
            bytes.extend(b.to_le_bytes());
            bytes.push(tagged as u8);
            let total = [a, b].iter().fold(0u64, |total, n| {
                total
                    .saturating_add(if tagged { 7 } else { 0 })
                    .saturating_add(*n)
            });
            bytes.extend(total.to_le_bytes());
            vector("charges", &bytes);
        }
    }
}

fn confirmed_vectors() {
    for first in 0..=6u8 {
        for last in 0..=6u8 {
            let keys: Vec<_> = [1, 3, 5]
                .into_iter()
                .filter(|k| first <= *k && *k <= last)
                .collect();
            let mut bytes = vec![first, last, keys.len() as u8];
            bytes.extend(keys);
            vector("confirmed", &bytes);
        }
    }
}

fn distinct_vectors() {
    for a in 0u8..=2 {
        for b in 0u8..=2 {
            let mut bytes = vec![a, b, 0];
            if a < 2 && b < 2 {
                let mut names = vec![(0u8, 0u8), (1 - a, 1), (2 - a - b, 2)];
                names.dedup_by_key(|n| n.0);
                bytes[2] = names.len() as u8;
                bytes.extend(names.into_iter().map(|n| n.1));
            }
            vector("distinct", &bytes);
        }
    }
}
