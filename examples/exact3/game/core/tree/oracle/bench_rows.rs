// Links' Data alone, in one process: the original derive (generate.py's
// copy of hier.rs) against the adapter's codec.rs over K, on the same
// 1,000 rows (every presence mask), 1,000 times each way, alternating
// seven pairs. The K side includes the ABI crossing per row. Prints the
// median nanoseconds per row of encode and of decode for each side.
#![allow(dead_code)]
use exact_game_core::{
    data::{self, DecodeError, Reader, Wire, Writer},
    Data, Entity,
};
mod k {
    #![allow(dead_code, unused_imports)]
    include!("abi/tree.rs");
}
include!("original_links.rs");
mod candidate_codec {
    #![allow(dead_code)]
    use super::k;
    use exact_game_core::Entity;
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Links {
        pub parent: Option<Entity>,
        pub prev: Option<Entity>,
        pub next: Option<Entity>,
        pub first: Option<Entity>,
        pub last: Option<Entity>,
    }
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct WorldMatrix(pub [[f32; 4]; 4]);
    include!("candidate_codec.rs");
}

fn rows() -> Vec<[Option<Entity>; 5]> {
    (0..1000u32)
        .map(|i| std::array::from_fn(|f| (i >> f & 1 != 0).then(|| Entity { index: i * 5 + f as u32, generation: i ^ 0x55 })))
        .collect()
}

fn time<T: Data>(make: impl Fn([Option<Entity>; 5]) -> T, check: impl Fn(&T) -> u64) -> (f64, f64, u64) {
    let values: Vec<T> = rows().into_iter().map(make).collect();
    let mut w = Writer::new();
    let start = std::time::Instant::now();
    for _ in 0..1000 {
        w.clear();
        for v in &values {
            std::hint::black_box(v).encode(&mut w);
        }
    }
    let encode = start.elapsed().as_nanos() as f64 / 1e6;
    let bytes = w.into_bytes();
    let mut sum = 0u64;
    let start = std::time::Instant::now();
    for _ in 0..1000 {
        let mut r = Reader::new(std::hint::black_box(&bytes));
        for _ in 0..values.len() {
            sum = sum.wrapping_add(check(&T::decode(&mut r).unwrap()));
        }
    }
    let decode = start.elapsed().as_nanos() as f64 / 1e6;
    (encode, decode, sum)
}

fn main() {
    let words = |r: [Option<Entity>; 5]| r.iter().fold(0u64, |s, e| s.wrapping_mul(31).wrapping_add(e.map_or(7, |v| v.index as u64)));
    let stock = || time(|r| { let [parent, prev, next, first, last] = r; Links { parent, prev, next, first, last } }, |l| words([l.parent, l.prev, l.next, l.first, l.last]));
    let over_k = || time(|r| { let [parent, prev, next, first, last] = r; candidate_codec::Links { parent, prev, next, first, last } }, |l| words([l.parent, l.prev, l.next, l.first, l.last]));
    let _ = (stock(), over_k());
    let (mut s, mut kk) = (Vec::new(), Vec::new());
    for pair in 0..7 {
        if pair % 2 == 0 { s.push(stock()); kk.push(over_k()); } else { kk.push(over_k()); s.push(stock()); }
        assert_eq!(s[pair].2, kk[pair].2);
        println!("rows pair {},{:.2},{:.2},{:.2},{:.2}", pair + 1, s[pair].0, kk[pair].0, s[pair].1, kk[pair].1);
    }
    let median = |v: &mut Vec<f64>| { v.sort_by(|a, b| a.partial_cmp(b).unwrap()); v[v.len() / 2] };
    let col = |f: fn(&(f64, f64, u64)) -> f64, v: &Vec<(f64, f64, u64)>| median(&mut v.iter().map(f).collect::<Vec<f64>>());
    println!("rows median ns per row: encode rust {:.2} k {:.2}; decode rust {:.2} k {:.2}",
        col(|x| x.0, &s), col(|x| x.0, &kk), col(|x| x.1, &s), col(|x| x.1, &kk));
}
