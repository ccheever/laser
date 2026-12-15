include!(env!("AIM_STORE"));
fn scale(arm: &str, n: u32) -> u128 {
    let start = std::time::Instant::now();
    if arm == "k" {
        let mut s = host::Session::new(1).unwrap();
        s.create(0).unwrap();
        for key in (0..n).rev() {
            assert!(s.put(0, key, u64::from(key), false).unwrap());
        }
        std::hint::black_box(&s);
    } else {
        let mut m = std::collections::BTreeMap::new();
        for key in (0..n).rev() {
            m.insert(key, u64::from(key));
        }
        std::hint::black_box(&m);
    }
    start.elapsed().as_nanos()
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("scale") {
        for size in [5_000, 10_000, 20_000, 40_000] {
            for i in 0..11 {
                let mut arms = ["rust", "k", "control"];
                arms.rotate_left(i % 3);
                for arm in arms {
                    println!("map {size} {i} {arm} {}", scale(arm, size));
                }
            }
        }
        return;
    }
    let mut s = host::Session::new(2).unwrap();
    assert!(s.pending(0).is_err());
    s.create(0).unwrap();
    assert_eq!(s.pending(0), Ok(0));
    assert_eq!(s.index(0, 0), Ok(u32::MAX));
    assert_eq!(s.pop(0), Ok(u32::MAX));
    for i in 0..8 {
        assert_eq!(s.append(0), Ok(i));
    }
    for i in 0..4 {
        assert_eq!(s.pop(0), Ok(i));
    }
    for i in [0, 1, 2, 3, 8, 9] {
        assert_eq!(s.append(0), Ok(i));
    }
    assert_eq!(s.pending(0), Ok(10));
    for (i, id) in [4, 5, 6, 7, 0, 1, 2, 3, 8, 9].into_iter().enumerate() {
        assert_eq!(s.index(0, i as u32), Ok(id));
    }
    for id in [4, 5, 6, 7, 0, 1, 2, 3, 8, 9] {
        assert_eq!(s.pop(0), Ok(id));
    }
    for id in [10, 0, 3, 7, u32::MAX] {
        assert_eq!(s.has(0, id), Ok(false));
        assert_eq!(s.put(0, id, u64::from(id) + 1, false), Ok(true));
        assert_eq!(s.has(0, id), Ok(true));
        assert_eq!(s.get(0, id), Ok(u64::from(id) + 1));
    }
    for id in [3, u32::MAX, 0, 10, 7] {
        assert_eq!(s.put(0, id, 0, true), Ok(true));
        assert_eq!(s.has(0, id), Ok(false));
        assert_eq!(s.get(0, id), Ok(0));
    }
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert_eq!(s.pending(0), Ok(0));
    assert_eq!(s.append(0), Ok(0));
    // Descending inserts, replacements, holes and reuse exercise rehash
    // and deletion across the end of the bucket array.
    let mut reference = std::collections::BTreeMap::new();
    for round in 0..3 {
        for key in (0..40_000u32).rev() {
            let dims = u64::from(key).rotate_left(37) ^ round;
            let clear = round == 1 && key % 3 != 0;
            if clear {
                reference.remove(&key);
            } else {
                reference.insert(key, dims);
            }
            assert_eq!(s.put(0, key, dims, clear), Ok(true));
        }
        for key in 0..=40_000 {
            let entry = reference.get(&key).copied();
            assert_eq!(s.has(0, key), Ok(entry.is_some()));
            assert_eq!(s.get(0, key), Ok(entry.unwrap_or(0)));
        }
    }
    println!("owner checks passed");
}
