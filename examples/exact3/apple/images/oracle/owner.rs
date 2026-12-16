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
    pending(&mut s);
    assert!(s.pending(0).is_err());
    s.create(0).unwrap();
    windows(&mut s);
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
fn pending(s: &mut host::Session) {
    use std::collections::VecDeque;
    s.create(1).unwrap();
    let mut dst = [0; 2];
    assert_eq!(s.identity(1, &mut dst), Ok(false));
    assert_eq!(s.remember(1, 91, 65), Ok(true));
    assert_eq!(s.identity(1, &mut [0]), Ok(false));
    assert_eq!(s.identity(1, &mut dst), Ok(true));
    assert_eq!(dst, [91, 65]);
    let max = u32::MAX;
    assert_eq!(s.release(1), Ok(max));
    assert_eq!(s.header(1, 0, &mut [0; 25]), Ok(false));
    assert_eq!(s.load(1, 0, &mut [], &mut []), Ok(false));
    assert_eq!(s.enqueue(1, &[0; 22], &[], &[]), Ok(max));
    let mut used = [0usize; 2];
    let mut retired = [0usize; 2];
    let mut reference = VecDeque::new();
    let values = [
        0.0f64.to_bits(),
        (-0.0f64).to_bits(),
        1,
        (-f64::INFINITY).to_bits(),
        f64::INFINITY.to_bits(),
        f64::NAN.to_bits(),
        0x7ff0000000000001,
        f64::MAX.to_bits(),
    ];
    let mut x = 0x123456789abcdefu64;
    for i in 0..4096usize {
        let mut row = [0u64; 23];
        for (j, w) in row.iter_mut().enumerate() {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
            *w = match j {
                0 | 6 | 13 | 22 => x >> 63,
                1 | 2 | 3 | 8 | 12 | 16 => x,
                14 | 15 => values[(i + j) % values.len()],
                _ => x >> 32,
            };
        }
        let bytes = (0..i % 31).map(|n| (n ^ i) as u8).collect::<Vec<_>>();
        let chain = (0..2 * (i % 5)).map(|n| x ^ (n as u64)).collect::<Vec<_>>();
        let id = s.enqueue(1, &row, &bytes, &chain).unwrap();
        assert_ne!(id, max);
        used[0] += bytes.len();
        used[1] += chain.len();
        assert_eq!(s.header(1, id, &mut [0; 24]), Ok(false));
        assert_eq!(
            s.load(
                1,
                id,
                &mut vec![0; bytes.len() + 1],
                &mut vec![0; chain.len()]
            ),
            Ok(false)
        );
        assert_eq!(
            s.load(
                1,
                id,
                &mut vec![0; bytes.len()],
                &mut vec![0; chain.len() + 1]
            ),
            Ok(false)
        );
        reference.push_back((id, row, bytes, chain));
        if i % 17 != 16 && i < 4095 {
            continue;
        }
        let n = if i == 4095 { reference.len() } else { 15 };
        for _ in 0..n {
            let (slot, row, bytes, chain) = reference.pop_front().unwrap();
            assert_eq!(s.index(1, 0), Ok(slot));
            let mut header = [0; 25];
            assert_eq!(s.header(1, slot, &mut header), Ok(true));
            for j in 0..23 {
                if (j == 14 || j == 15) && f64::from_bits(row[j]).is_nan() {
                    assert!(f64::from_bits(header[j]).is_nan());
                } else {
                    assert_eq!(header[j], row[j], "{i} {j}");
                }
            }
            assert_eq!(header[23], bytes.len() as u64);
            assert_eq!(header[24], chain.len() as u64);
            let mut a = vec![0; bytes.len()];
            let mut b = vec![0; chain.len()];
            assert_eq!(s.load(1, slot, &mut a, &mut b), Ok(true));
            assert_eq!(a, bytes);
            assert_eq!(b, chain);
            assert_eq!(s.release(1), Ok(slot));
            assert_eq!(s.header(1, slot, &mut header), Ok(false));
            assert_eq!(s.load(1, slot, &mut a, &mut b), Ok(false));
            retired[0] += a.len();
            retired[1] += b.len();
            for k in 0..2 {
                if retired[k] * 2 >= used[k] {
                    used[k] -= retired[k];
                    retired[k] = 0;
                }
            }
            assert_eq!(s.retained(1), Ok(used[0] as u64 | ((used[1] as u64) << 32)));
        }
    }
    assert!(reference.is_empty());
    assert_eq!(s.release(1), Ok(max));
    s.destroy(1).unwrap();
}

fn windows(s: &mut host::Session) {
    for width in [0, 1, 3, i32::MAX as u32, u32::MAX] {
        for n in [
            0,
            1,
            2,
            3,
            4,
            (1 << 31) - 1,
            1 << 31,
            (1 << 32) - 1,
            1 << 32,
            (1 << 32) + 1,
            u64::MAX,
        ] {
            assert_eq!(s.part(0, n, width), Ok(n.min(width.into()) as u32));
            for (a, b) in [(n, 0), (0, n), (n, n)] {
                assert_eq!(s.inline_payload(0, a, b, width), Ok(n <= u64::from(width)));
            }
        }
    }
    let max = u32::MAX;
    let limit = u64::from(max);
    assert_eq!(s.enqueue(0, &[0; 23], &[1, 2], &[1, 2, 3]), Ok(0));
    for (a, b, ok) in [(2, 3, true), (1, 3, false), (2, 2, false)] {
        assert_eq!(s.inline_payload(0, limit - a, limit - b, max), Ok(ok));
    }
    assert_eq!(s.release(0), Ok(0));
}
