#![allow(dead_code, unused_imports)]
use exact_game_core::*;
use exact_game_core::data::encode;
include!("pagehash_def.rs");
mod k { include!(env!("SCHEMA_ABI")); }

fn check<T: PagedResource>(slot: &T, body: u32, p: &mut [u64], m: k::GcPagedMap,
    rows: &[u32], number: u32, nested: &[u8], fault: &str) -> usize {
    // Start with a stale memo to check invalidation even on a cached request.
    let mut memo = [T::ID, u64::from(body), 1, 123];
    for pass in 0..3 {
        let cached = pass != 1;
        let expected = slot.paged_hash(cached);
        let mut answer = k::GcResourceHash::default();
        if fault != "skip" {
            answer = k::gc_engine_paged(T::ID, body, cached, true, pass == 0,
                m.index, m.rows, rows, number, nested, p, &mut memo).unwrap();
            if fault == "alter" { answer.digest ^= 1; }
        }
        assert!(answer.valid && answer.publish == (pass != 2), "body {body} pass {pass}");
        assert_eq!(answer.digest, expected, "body {body} pass {pass}");
        assert_eq!(memo[3], expected);
    }
    3
}

fn main() {
    let fault = std::env::args().nth(1).unwrap_or_default();
    let mut pages = vec![0; 8192];
    let m = k::gc_pages_create(&mut pages, false).unwrap();
    let mut map = Map { values: PagedMap::new() };
    let mut list = Values { values: PagedVec::new() };
    let mut rows = vec![];
    let mut counts = [0; 4];
    for i in 0..80u32 {
        let key = match i { 0 => i32::MIN, 1 => i32::MAX, 2 | 79 => -700, _ => i as i32 - 40 };
        let value = i.wrapping_mul(123456789);
        map.values.insert(key, value);
        list.values.push(value);
        rows.push(value);
        let status = k::gc_pages_write(&mut pages, m, u64::from(key as u32 ^ (1<<31)), value, 0).unwrap();
        assert!(status.status <= 1);
        let nested = record::value(value);
        counts[0] += check(&map, 1, &mut pages, m, &[], 0, &[], &fault);
        counts[1] += check(&list, 2, &mut pages, m, &rows, 0, &[], &fault);
        counts[2] += check(&scalar::Value(value), 3, &mut pages, m, &[], value, &[], &fault);
        counts[3] += check(&nested, 4, &mut pages, m, &[], 0, &encode(&nested), &fault);
    }
    assert!(k::gc_pages_drop(&mut pages, m).unwrap());
    println!("{counts:?}");
}
