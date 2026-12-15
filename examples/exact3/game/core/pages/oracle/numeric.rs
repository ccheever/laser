// Exercise the independent K row owner at multiple directory heights.
// These comparisons use stock PagedMap directly, without the overlay.
use exact_game_core::{data, PagedMap};
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("PAGES_ABI"));
}
use k::*;
include!("rolls.rs");

fn compare(p: &mut [u64], m: GcPagedMap, map: &PagedMap<u32, u32>) {
    let reference = data::encode(map);
    let mut dst = vec![0; reference.len()];
    let n = gc_paged_map_encode(p, m, 0, &mut dst).unwrap();
    assert_eq!(n as usize, reference.len());
    assert_eq!(dst, reference);
    for cached in [true, true, false] {
        let r = gc_paged_map_digest(p, m, 0, cached).unwrap();
        assert_eq!(r.kind, 0);
        assert_eq!(r.key, map.digest(cached));
    }
}

fn main() {
    let mut buf = vec![0; 500_000];
    let p = &mut buf[..];
    let mut writes = 0;
    for n in [1, 20, 40, 700, 6000, 8192u32] {
        let m = gc_pages_create(p, false).unwrap();
        let mut map = PagedMap::new();
        let mut roll = rolls(n as u64 * 7919 + 1);
        for i in 0..n {
            let key = (roll() % (4 * n as u64)) as u32 * 2;
            let old = map.insert(key, i);
            let r = gc_pages_write(p, m, key as u64, i, 0).unwrap();
            assert_eq!(r.status, u32::from(old.is_some()));
            assert_eq!(r.slot, old.unwrap_or_default());
            writes += 1;
        }
        compare(p, m, &map);
        let held = gc_pages_fork(p, m).unwrap();
        let before = map.clone();
        let keys: Vec<_> = map.iter().map(|(k, _)| *k).collect();
        for (i, key) in keys.iter().copied().enumerate().step_by(3) {
            let r = gc_pages_write(p, m, key as u64, 0, 1).unwrap();
            assert_eq!(r.status, 1);
            assert_eq!(r.slot, map.remove(&key).unwrap());
            writes += 1;
            if i % 2 == 0 {
                let r = gc_pages_write(p, m, key as u64, i as u32, 0).unwrap();
                assert_eq!(r.status, 0);
                assert!(map.insert(key, i as u32).is_none());
                writes += 1;
            }
        }
        compare(p, m, &map);
        compare(p, held, &before);
        let mut changes = vec![];
        map.changes(&before, |key| changes.push(key as u64));
        let mut dst = vec![0; keys.len()];
        let r = gc_paged_map_changes(p, m, held, &mut dst, u32::MAX).unwrap();
        assert_eq!(r.status, 0);
        assert_eq!(&dst[..r.count as usize], changes);
        let mut scan = map.sorted_reader();
        let mut path = [0; 40];
        for (i, key) in keys.iter().copied().enumerate() {
            let r = gc_pages_probe(p, m, &mut path, i == 0, key as u64).unwrap();
            assert_eq!(scan(&key), (r.kind == 1).then_some((r.key as u32, r.slot)));
        }
        drop(scan);
        for key in keys {
            let r = gc_pages_write(p, m, key as u64, 0, 1).unwrap();
            let old = map.remove(&key);
            assert_eq!(r.status, u32::from(old.is_some()));
            assert_eq!(r.slot, old.unwrap_or_default());
            writes += 1;
        }
        compare(p, m, &map);
        assert_eq!(gc_paged_map_depth(p, m.index).unwrap(), 1);
        assert!(gc_pages_drop(p, held).unwrap() && gc_pages_drop(p, m).unwrap());
        assert_eq!(p[0], p[2]);
    }
    let mut signed = PagedMap::new();
    for key in [i32::MIN, -700, -7, 0, 3, 90, i32::MAX] {
        signed.insert(key, key as u32);
    }
    let bytes = data::encode(&signed);
    let r = gc_paged_map_decode(p, &bytes, 1, false).unwrap();
    assert_eq!(r.status, 0);
    let m = GcPagedMap {
        index: r.index,
        rows: r.rows,
    };
    assert_eq!(
        gc_paged_map_digest(p, m, 1, true).unwrap().key,
        signed.digest(true)
    );
    let mut out = vec![0; bytes.len()];
    assert_eq!(
        gc_paged_map_encode(p, m, 1, &mut out).unwrap() as usize,
        bytes.len()
    );
    assert_eq!(out, bytes);
    assert!(gc_pages_drop(p, m).unwrap());
    assert_eq!(p[0], p[2]);
    println!("{writes} numeric operations and signed boundary round trip matched");
    hinted(p);
}
// Compare batches with the unmodified Rust stream, including stale
// hints whose dead cells can still contain the requested key.
fn hinted(p: &mut [u64]) {
    let regression: [(u32, u32, u32); 13] = [
        (8, 2565807837, 0),
        (8, 251800906, 0),
        (4, 1077711985, 1),
        (4, 2132353413, 1),
        (3, 548145595, 2),
        (3, 1560797602, 2),
        (3, 133126858, 2),
        (8, 3787522885, 4),
        (8, 604510146, 4),
        (4, 1328486368, 6),
        (0, 4260003197, 25),
        (5, 2764484702, 38),
        (2, 4029008959, 41),
    ];
    let (mut batches, mut writes, mut probes) = (0, 0, 0);
    for seed in 0..256u64 {
        let m = gc_pages_create(p, false).unwrap();
        let mut map = PagedMap::new();
        let mut roll = rolls(7919 * seed + 1);
        let n = [5, 1, 31, 32, 33, 63, 64, 97][seed as usize % 8];
        for i in 0..n {
            let key = if seed == 0 {
                [9, 4, 3, 5, 8][i as usize]
            } else {
                i
            };
            map.insert(key, key);
            assert_eq!(gc_pages_write(p, m, key as u64, key, 0).unwrap().status, 0);
        }
        for round in 0..12 {
            let mut slots = Vec::new();
            let mut scan = map.sorted_reader();
            for key in 0..128 {
                if let Some((_, slot)) = scan(&key) {
                    slots.push((key, slot));
                }
            }
            drop(scan);
            let remove = if seed == 0 && round == 0 {
                9
            } else {
                slots[roll() as usize % slots.len()].0
            };
            let r = gc_pages_write(p, m, remove as u64, 0, 1).unwrap();
            assert_eq!(r.status, 1);
            assert_eq!(map.remove(&remove), Some(r.slot));
            let mut batch = regression;
            if seed != 0 || round != 0 {
                for (i, edit) in batch.iter_mut().enumerate() {
                    let (key, slot) = slots[roll() as usize % slots.len()];
                    let hint = match i {
                        3 => map.len() as u32,
                        4 => u32::MAX,
                        5 => slot ^ 32,
                        6 => slot + 1,
                        7 => 0,
                        8 => 31,
                        9 => 32,
                        10 => roll() as u32 % 128,
                        _ => slot,
                    };
                    *edit = (
                        if i >= 10 { roll() as u32 % 128 } else { key },
                        roll() as u32,
                        hint,
                    );
                }
            }
            let edits: Vec<u64> = batch
                .iter()
                .flat_map(|&(k, v, h)| [k as u64, v as u64, h as u64])
                .collect();
            map.insert_hinted(batch.into_iter());
            assert_eq!(
                gc_pages_hints(p, m, &edits).unwrap() as usize,
                batch.len(),
                "seed {seed}, round {round}"
            );
            compare(p, m, &map);
            batches += 1;
            writes += batch.len();
            let mut scan = map.sorted_reader();
            let mut path = [0; 40];
            for key in (0..128).chain([u32::MAX]) {
                let r = gc_pages_probe(p, m, &mut path, key == 0, key as u64).unwrap();
                assert!(r.kind <= 1);
                assert_eq!(
                    scan(&key),
                    (r.kind == 1).then_some((r.key as u32, r.slot)),
                    "seed {seed}, round {round}, key {key}"
                );
                probes += 1;
            }
        }
        assert!(gc_pages_drop(p, m).unwrap());
        assert_eq!(p[0], p[2]);
    }
    println!("{batches} hinted batches {writes} edits {probes} probes matched");
}
