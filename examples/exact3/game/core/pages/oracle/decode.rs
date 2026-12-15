// Direct ABI vs unmodified PagedMap::decode, including successful prefixes.
use exact_game_core::{
    data::{self, Data, Reader},
    Entity, PagedMap,
};
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("PAGES_ABI"));
}
use k::*;
include!("rolls.rs");

fn input(layout: u32, i: usize, next: &mut impl FnMut() -> u64) -> Vec<u8> {
    let mode = i % 16;
    let count = (next() % 9) as u32;
    let mut bytes = count.to_le_bytes().to_vec();
    let start = next() as u32;
    for j in 0..count {
        let mut word = match mode {
            0 | 1 | 2 => next() as u32,
            3 => start,
            4 => u32::MAX - j,
            5 => j,
            6 => u32::MAX - count + j,
            _ => start.wrapping_add(j),
        };
        if layout % 3 == 1 {
            word ^= 1 << 31
        }
        bytes.extend(word.to_le_bytes());
        if layout % 3 == 2 {
            let generation = if mode == 3 {
                (next() % 3) as u32
            } else {
                next() as u32
            };
            bytes.extend(generation.to_le_bytes());
        }
        if layout < 3 {
            bytes.extend((next() as u32).to_le_bytes());
        }
    }
    match mode {
        0 | 7 => bytes[..4].copy_from_slice(&(next() as u32).to_le_bytes()),
        8 => bytes[..4].copy_from_slice(&u32::MAX.to_le_bytes()),
        9 => bytes.extend(next().to_le_bytes()),
        10 => {
            let p = next() as usize % bytes.len();
            bytes[p] ^= next() as u8;
        }
        11 => bytes.truncate(next() as usize % 4),
        12..=15 => bytes.truncate(next() as usize % bytes.len()),
        _ => {}
    }
    bytes
}

fn run<K: Data + Copy + Ord + 'static, V: Data + Copy + 'static>(layout: u32) {
    let seed = 0x671d_105d_34ac_2e09 ^ (layout as u64);
    let mut next = rolls(seed);
    let mut p = vec![0; 4 + 72 * 32];
    let mut counts = [0u64; 4];
    for i in 0..1_200_000 {
        let b = input(layout, i, &mut next);
        let mut reader = Reader::new(&b);
        let expected = PagedMap::<K, V>::decode(&mut reader);
        let result = gc_paged_map_decode(&mut p, &b, layout % 3, layout >= 3);
        macro_rules! same {
            ($a:expr,$b:expr) => {
                assert_eq!($a, $b, "layout={layout} seed={seed:x} i={i} bytes={b:?}")
            };
        }
        same!(result.is_ok(), true);
        let r = result.unwrap();
        match expected {
            Ok(map) => {
                same!(r.status, 0);
                same!(r.at as usize, reader.position());
                let m = GcPagedMap {
                    index: r.index,
                    rows: r.rows,
                };
                let encoded = data::encode(&map);
                let mut dst = vec![0; encoded.len()];
                same!(
                    gc_paged_map_encode(&p, m, layout % 3, &mut dst).unwrap() as usize,
                    encoded.len()
                );
                same!(dst, encoded);
                for cached in [true, false] {
                    let hash = gc_paged_map_digest(&mut p, m, layout % 3, cached).unwrap();
                    same!(hash.kind, 0);
                    same!(hash.key, map.digest(cached));
                }
                same!(gc_pages_drop(&mut p, m).unwrap(), true);
            }
            Err(error) => {
                let (status, at) = match &error {
                    data::DecodeError::End { at } => (1, *at),
                    data::DecodeError::Invalid {
                        at,
                        what: "a count within the bytes",
                    } => (2, *at),
                    data::DecodeError::Invalid { at, .. } => (3, *at),
                    _ => panic!("unexpected {error} layout={layout} i={i} bytes={b:?}"),
                };
                same!(
                    (r.status, r.at as usize, r.index, r.rows),
                    (status, at, 0, 0)
                );
                let mut text = [0; 128];
                let n = gc_pages_decode_error(r.status, r.at, &mut text).unwrap();
                same!(&text[..n as usize], error.to_string().as_bytes());
            }
        }
        same!(p[0], p[2]);
        counts[r.status as usize] += 1;
    }
    assert!(counts.iter().all(|n| *n > 0));
    println!(
        "layout {layout} seed {seed:x} accepted {} end {} count {} order {}",
        counts[0], counts[1], counts[2], counts[3]
    );
}

fn main() {
    run::<u32, u32>(0);
    run::<i32, u32>(1);
    run::<Entity, u32>(2);
    run::<u32, ()>(3);
    run::<i32, ()>(4);
    run::<Entity, ()>(5);
}
