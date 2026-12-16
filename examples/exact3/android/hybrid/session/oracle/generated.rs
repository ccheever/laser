use std::collections::{BTreeSet, HashMap};
use std::hint::black_box;
mod ah_k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}
mod banks {
    use super::ah_k as k;
    include!(concat!(env!("AH_SRC"), "/adapter/stores.rs"));
}

fn draw(s: &mut u64) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s as u32
}
fn main() {
    let n = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut seed = 0x6793f51a3d79_u64;
    let mut sets = [banks::Members::default(), banks::Members::default()];
    let mut oracle = [BTreeSet::new(), BTreeSet::new()];
    let mut map = banks::Labels::default();
    let mut labels = HashMap::new();
    let mut changed = 0;
    let mut hits = 0;
    let mut replaced = 0;
    let mut refused = 0;
    let mut mixed = 0;
    let edges = [
        0,
        1,
        0x8000000000000000,
        0x8000000000000001,
        0x7ff0000000000000,
        0xfff0000000000000,
        0x7ff8000000000001,
        0xfff8000000000001,
        0x7ff0000000000001,
        0x0010000000000000,
        0x7fefffffffffffff,
        0x3ff0000010000000,
    ];
    let mut message = [0u8; 160];
    for i in 0..n {
        let random = draw(&mut seed);
        let j = (random & 1) as usize;
        let id = (draw(&mut seed) % 49).wrapping_sub(1);
        let (observed, expected) = if random & 2 == 0 {
            (sets[j].insert(id), oracle[j].insert(id))
        } else {
            (sets[j].remove(&id), oracle[j].remove(&id))
        };
        assert_eq!(observed, expected, "step {i} id {id} side {j}");
        changed += observed as usize;
        assert_eq!(sets[j].is_empty(), oracle[j].is_empty());
        assert_eq!(sets[j].contains(&id), oracle[j].contains(&id));
        let diff = random & 4 != 0;
        let mut got = sets[0].merge(&sets[1], diff);
        if diff {
            assert!(
                got.by_ref()
                    .eq(oracle[0].symmetric_difference(&oracle[1]).copied()),
                "xor {i}"
            );
        } else {
            assert!(
                got.by_ref().eq(oracle[0].union(&oracle[1]).copied()),
                "union {i}"
            );
        }
        if i % 101 == 0 {
            labels.clear();
            map = banks::Labels::default();
        }
        let v = match i % 11 {
            0 => String::new(),
            1 => "ש\0🚦\n".into(),
            2 => "x".repeat(255),
            _ => format!(
                "t{}{}",
                random,
                char::from_u32(random % 0x110000).unwrap_or('�')
            ),
        };
        map.insert(id, &v);
        replaced += labels.insert(id, v).is_some() as usize;
        let key = if random & 8 == 0 {
            id
        } else {
            draw(&mut seed) % 51
        };
        let name = map.get(&key);
        assert_eq!(name, labels.get(&key).map(String::as_str), "name {i} {key}");
        hits += name.is_some() as usize;

        let (lo, hi) = if i < edges.len() * edges.len() {
            (edges[i / edges.len()], edges[i % edges.len()])
        } else {
            let a = seed;
            draw(&mut seed);
            (a, seed)
        };
        let cast = |x| (black_box(f64::from_bits(x)) as f32).to_bits() as u64;
        let expected = cast(lo) | (cast(hi) << 32);
        let got = ah_k::ah_lib_quiet_interval(lo, hi).unwrap();
        assert_eq!(got, expected, "cast {i} {lo:x} {hi:x}");

        // The package operation tests a byte prefix, not a text decoder.
        // Compare valid strings to str::starts_with and arbitrary bytes
        // to the corresponding byte predicate, including all tag values.
        let mut buf = [0u8; 128];
        let len = if i < 256 { 128 } else { random as usize % 129 };
        for (p, b) in buf.iter_mut().enumerate() {
            *b = (p as u8).wrapping_add(i as u8);
        }
        if i % 3 != 0 {
            buf[..6].copy_from_slice(b"local/");
        }
        let split = if i % 2 == 0 {
            0
        } else {
            (random as usize >> 8) % (len + 1)
        };
        let linked = random & 64 != 0;
        let need = !linked
            && [&buf[..split], &buf[split..len]].into_iter().any(|p| {
                std::str::from_utf8(p)
                    .map_or_else(|_| p.starts_with(b"local/"), |s| s.starts_with("local/"))
            });
        let len_out = ah_k::ah_core_engine_boot(
            &[(linked as u32) << 8, 0, 1, 1, 0],
            &[split as u32, len as u32],
            &buf[..len],
            &mut message,
        )
        .unwrap() as usize;
        let expected = if need {
            "Android app-owned operations require exact_local_calls"
        } else {
            ""
        };
        assert_eq!(
            &message[..len_out],
            expected.as_bytes(),
            "package {i} {split} {len}"
        );
        refused += need as usize;
        mixed += diff as usize;
    }
    println!("members {n} {changed} {mixed}");
    println!("labels {n} {hits} {replaced}");
    println!("quiet_bits {n} {}", edges.len() * edges.len());
    println!("packages {n} {refused}");
}
