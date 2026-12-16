use super::*;
pub fn run() {
    let seed = 0x636174616c6f6721u64;
    let mut x = seed;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    verified::compare(seed, 1024, true);
    let mut hits = [0; 9];
    let mut key_state = seed;
    let mut ids = Vec::new();
    let mut unique = std::collections::BTreeMap::new();
    for i in 0..1_000_000 {
        key_state = key_state.wrapping_mul(6364136223846793005).wrapping_add(1);
        ids.clear();
        unique.clear();
        let last = i % 2 != 0;
        for j in 0..(key_state % 9) {
            let id = format!("{:064x}", (key_state >> (4 * j + 8)) % 8);
            if last {
                unique.insert(id.clone(), j as usize);
            } else {
                unique.entry(id.clone()).or_insert(j as usize);
            }
            ids.push(id);
        }
        let mut expected = vec![0; ids.len()];
        for (rank, index) in unique.values().enumerate() {
            expected[*index] = 1 + rank as u32;
        }
        assert_eq!(driver::key_ranks(&ids, last), (unique.len(), expected), "signature keys {i}");
        hits[7] += usize::from(unique.len() == ids.len());
        let n = next();
        hits[8] += verified::compare(n, 1 + (i % 4) as usize, false) as usize;
        hits[6] += derive::trial(0, i as usize % 19, n, false) as usize;
        hits[5] +=
            anchor::trial(i % 4, ((n >> 4) % 8) as u32, n, n.rotate_left(17), false) as usize;
        let a = n.to_string();
        let b = next().to_string();
        let mut words = [""; 16];
        let count = (next() % 17) as usize;
        for word in &mut words[..count] {
            *word = ["a", "b", "é", "", "aaaa", "ab", "c", "y"][next() as usize % 8]
        }
        hits[0] += withdraw(&words[..count], false) as usize;
        let end = if i % 3 == 0 {
            next()
        } else {
            n.saturating_add(next() % 2000)
        };
        let now = match i % 5 {
            0 => None,
            1 => Some(next()),
            2 => Some(n.saturating_sub(next() % 600)),
            _ => Some(end.saturating_add(next() % 600)),
        };
        hits[1] += validity(
            n,
            end,
            if i % 4 == 0 { next() } else { next() % 3000 },
            now,
            false,
        ) as usize;
        let raw = match i % 6 {
            0 => format!("+{a}"),
            1 => format!("0{a}"),
            2 => format!("{a}{b}"),
            _ => a.clone(),
        };
        hits[2] += number(&raw, false) as usize;
        let mut h = [0; 32];
        for v in h.chunks_exact_mut(8) {
            v.copy_from_slice(&next().to_le_bytes());
        }
        let mut hash = release::signature_hex(&h);
        if i % 2 == 0 {
            hash.replace_range(63.., "G");
        }
        hits[3] += digest(&hash, false) as usize;
        text(
            n,
            next() as usize,
            i % 2 == 0,
            &[(&hash, (i % 3 == 0).then_some(&*a), &b, i % 4 == 0)],
            false,
        );
        hits[4] += 1;
    }
    for (kind, ok) in [
        "withdraw", "validity", "number", "digest", "text", "anchor", "derive", "signatures", "verified",
    ]
    .into_iter()
    .zip(hits)
    {
        assert!(ok > 0 && (kind == "text" || ok < 1_000_000));
        let other = if kind == "withdraw" {
            "with_withdrawal"
        } else {
            "refused"
        };
        println!(
            "{}",
            json!({"kind":kind,"seed":seed,"ok":ok,(other):1_000_000-ok})
        );
    }
}
