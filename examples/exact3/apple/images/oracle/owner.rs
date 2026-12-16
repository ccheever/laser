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
    flight(&mut s);
    pairs(&mut s);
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
fn flight(s: &mut host::Session) {
    let trace = include_str!(concat!(env!("AIM_ORACLE"), "/runtime.tsv"));
    let mut ack = [0; 3];
    for active in [true, false] {
        if active {
            assert!(s.scene(0, 28).unwrap());
            assert_eq!(
                s.take_step(0, 3, 1, true, 28, 1, 2, true, false, true, false, false),
                Ok(5)
            );
            assert_eq!(
                s.take_step(0, 0, 1, true, 28, 1, 2, true, false, true, false, false),
                Ok(0)
            );
        }
        for row in trace.lines().filter(|line| line.starts_with("flight ")) {
            let mut fields = row.split_whitespace().skip(1);
            if active != fields.next().unwrap().parse::<bool>().unwrap() {
                continue;
            }
            let [session, rev, gen, code, mapping]: [u64; 5] = fields
                .map(|f| f.parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let expected = if code == 0 { 32 } else { code as u32 };
            assert_eq!(
                s.flight_step(0, 0, 1, 2, session, rev, gen as u32, false, false, 0, &mut ack),
                Ok(expected)
            );
            assert_eq!(s.inner(0, 1, rev), Ok(mapping));
        }
        if active {
            for (phase, code) in [(1, 33), (2, 0)] {
                assert_eq!(
                    s.flight_step(0, phase, 1, 2, 28, 1, 2, false, false, 0, &mut ack),
                    Ok(code)
                );
                assert_eq!(ack, [28, 1, 2]);
            }
        }
    }
    assert!(s.scene(0, 77).unwrap());
    assert_eq!(
        s.take_step(0, 3, 56, true, 77, 91, 9, true, true, false, true, true),
        Ok(6)
    );
    assert_eq!(s.inner(0, 56, 56), Ok(91));
    assert_eq!(
        s.flight_step(0, 0, 56, 9, 77, 56, 9, true, false, 0, &mut [0; 2]),
        Ok(255)
    );
    assert_eq!(
        s.flight_step(0, 0, 56, 9, 77, 56, 9, true, false, 0, &mut [0; 4]),
        Ok(255)
    );
    assert_eq!(
        s.flight_step(0, 0, 56, 9, 77, 56, 9, true, false, 0, &mut ack),
        Ok(36)
    );
    assert_eq!(ack, [77, 91, 9]);
    assert_eq!(
        s.flight_step(0, 2, 56, 9, 77, 56, 9, true, false, 0, &mut ack),
        Ok(34)
    );
    assert_eq!(
        s.flight_step(0, 3, 56, 9, 77, 56, 9, true, false, 0, &mut ack),
        Ok(0)
    );
    assert_eq!(s.inner(0, 56, 56), Ok(0));
}

fn pairs(s: &mut host::Session) {
    let max = u32::MAX;
    let mut nodes = [
        7, 1, 4, 0, 0, 2, 1, 3, 3, 2, 0, 0, 8, 3, 0, 0, 0, 0, 0, 9, 0,
    ];
    let mut removed = [11; 3];
    let roles = [7, 13, 0, 55, 7, 42];
    let tables = [8, 12, 8];
    let keys = [(45u64 << 32) + 7, 12, u64::MAX];
    assert_eq!(
        s.pair_rows(0, &mut nodes, &roles, 13, &tables, &keys, 8, &mut removed),
        Ok(2)
    );
    assert_eq!(
        nodes,
        [7, 1, 4, 0, 42, 15, 1, 3, 3, 2, 0, max, 21, 3, 0, 0, 0, 0, 55, 22, 0]
    );
    assert_eq!(removed, [7, max, 11]);
    assert_eq!(s.pair_rows(0, &mut [], &[], 0, &[], &[], 8, &mut []), Ok(0));
    assert_eq!(
        s.pair_rows(0, &mut nodes[..6], &[], 0, &[], &[], 8, &mut []),
        Ok(max)
    );
    assert_eq!(
        s.pair_rows(0, &mut [], &roles[..3], 0, &[], &[], 8, &mut []),
        Ok(max)
    );
    assert_eq!(
        s.pair_rows(0, &mut [], &[], 0, &tables, &keys[..2], 8, &mut removed),
        Ok(max)
    );
    assert_eq!(
        s.pair_rows(0, &mut [], &[], 0, &tables, &keys, 8, &mut removed[..2]),
        Ok(max)
    );
    assert_eq!(
        s.pair_rows(0, &mut [], &[], 0, &tables[..1], &keys, 8, &mut removed),
        Ok(max)
    );
    let mut one = [7, 1, 4, 0, 0, 7, 1];
    assert_eq!(
        s.pair_rows(0, &mut one, &[], max - 7, &[], &[], 8, &mut []),
        Ok(0)
    );
    assert_eq!(one[5], max);
    assert_eq!(
        s.pair_rows(0, &mut one, &[], 1, &[], &[], 8, &mut []),
        Ok(max)
    );
}
