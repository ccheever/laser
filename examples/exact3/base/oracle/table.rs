use std::collections::HashMap;
fn trace<K: std::hash::Hash + Eq + Copy>(
    keys: &[K],
    cap: usize,
    mut call: impl FnMut(&mut [u64], usize, u32, u32) -> u64,
) {
    let mut g = Seed(9855893);
    let mut slots = vec![0; cap * 2];
    let mut map = HashMap::new();
    for _ in 0..2000 {
        let j = g.next() as usize % keys.len();
        let op = (g.next() % 3) as u32;
        let v = g.next() as u32;
        let k = keys[j];
        let old = map.get(&k).copied();
        let before = slots.clone();
        let mut status = old.map_or(0, |v: u32| 0x100000000 | v as u64);
        if op == 1 {
            if map.len() == cap && old.is_none() {
                status = 0x300000000;
            } else {
                if old.is_none() {
                    status = 0x200000000;
                }
                map.insert(k, v);
            }
        }
        if op == 2 {
            map.remove(&k);
        }
        assert_eq!(call(&mut slots, j, op, v), status);
        if op == 0 || status == 0 || status == 0x300000000 {
            assert_eq!(slots, before);
        }
        assert_eq!(
            slots.chunks_exact(2).filter(|s| s[1] >> 32 == 1).count(),
            map.len()
        );
        for (i, k) in keys.iter().enumerate() {
            assert_eq!(
                call(&mut slots, i, 0, 0),
                map.get(k).map_or(0, |&v| 0x100000000 | v as u64)
            );
        }
    }
}
fn main() {
    bit_traces();
    let mut g = Seed(8757908);
    let mut keys: Vec<u64> = (0..40).map(|_| g.next()).collect();
    keys.extend([0, u64::MAX, 0]);
    let mut data = g.bytes(320);
    data.extend_from_within(..16);
    let mut ranges: Vec<_> = (0..40).map(|i| (i * 8, i % 9)).collect();
    ranges.extend([(0, 8), (320, 8), (3, 0)]);
    let slices: Vec<_> = ranges.iter().map(|&(i, n)| &data[i..i + n]).collect();
    for cap in [0, 1, 7, 32, 64] {
        trace(&keys, cap, |s, j, o, v| {
            base_map64(s, keys[j], o, v).unwrap()
        });
        trace(&slices, cap, |s, j, o, v| {
            base_map_bytes(s, &data, ranges[j].0 as u32, ranges[j].1 as u32, o, v).unwrap()
        });
    }
    let mut slots = [0; 128];
    assert_eq!(
        base_map_bytes(&mut slots, &data, u32::MAX, 2, 1, 2).unwrap(),
        0x400000000
    );
    assert_eq!(slots, [0; 128]);
    println!("20000 commands plus 860000 snapshots of keys");
    let mut map = HashMap::with_capacity(64);
    for (i, &k) in keys.iter().enumerate() {
        map.insert(k, i as u32);
        base_map64(&mut slots, k, 1, i as u32).unwrap();
    }
    bench(
        "lookup43",
        5000,
        || {
            bb(&keys)
                .iter()
                .map(|&k| base_map64(&mut slots, k, 0, 0).unwrap())
                .sum::<u64>()
        },
        || {
            bb(&keys)
                .iter()
                .map(|k| 0x100000000 | map[k] as u64)
                .sum::<u64>()
        },
    );
}

fn bit_traces() {
    let mut set = std::collections::BTreeSet::new();
    let mut words = [0; 4];
    let mut seed = Seed(17);
    for _ in 0..16384 {
        let id = (seed.next() % 261) as u32;
        let op = (seed.next() % 4) as u32;
        let want = if id >= 256 || op > 2 {
            2
        } else {
            let old = set.contains(&id) as u32;
            if op == 1 {
                set.insert(id);
            }
            if op == 2 {
                set.remove(&id);
            }
            old
        };
        assert_eq!(base_bit(&mut words, id, op).unwrap(), want);
        assert_eq!(
            words.iter().map(|w| w.count_ones()).sum::<u32>() as usize,
            set.len()
        );
    }
    println!("16384 dense membership operations");
}
