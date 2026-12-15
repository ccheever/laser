#[allow(dead_code)]
mod reference;
use reference::Index;
use std::io::{self, Write};

fn main() {
    let mut out = io::BufWriter::new(io::stdout());
    for seed in [0u32, 1, 2, 3, 7919, u32::MAX] {
        let mut map = Index::new();
        let mut held = None;
        let mut x = seed;
        for i in 0..112u32 {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            let k = match seed {
                0 => i,
                1 => 112 - i,
                2 => i % 33,
                3 if i < 2 => [0, u32::MAX][i as usize],
                _ => x % 96,
            };
            let op = if i < 50 || x % 3 == 0 { 0u32 } else { 1 };
            if i == 32 || i == 68 {
                held = Some(map.clone());
            }
            map.work.reset();
            let old = if op == 0 {
                map.insert_if_absent(k, i)
            } else {
                map.remove_entry(&k).map(|x| x.1)
            };
            let copies = map.work.counters().pages_copied() as u32;
            for word in [
                op,
                k,
                old.unwrap_or(u32::MAX),
                copies,
                map.len() as u32,
                map.depth() as u32,
            ] {
                out.write_all(&word.to_le_bytes()).unwrap();
            }
        }
        for m in [&map, held.as_ref().unwrap()] {
            for from in [0, 27, u32::MAX] {
                let mut hash = 0u64;
                for (&k, &v) in m.range(Some(&from), false) {
                    hash = hash
                        .wrapping_mul(7919)
                        .wrapping_add(k as u64)
                        .wrapping_add(v as u64 * 111);
                }
                out.write_all(&hash.to_le_bytes()).unwrap();
            }
        }
    }
}
