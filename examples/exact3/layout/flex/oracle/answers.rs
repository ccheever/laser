// Private methods are compiled from the same files as the stock crate.
// The observation build supplies only arguments, never expected answers.
#![allow(dead_code)]
extern crate exact_layout_flex;
mod alignment {
    include!(concat!(env!("LANE_ROOT"), "/rust/layout/flex/src/alignment.rs"));
}

use std::collections::BTreeSet;
use std::io::Write;

fn main() {
    let mut cases: BTreeSet<Vec<u64>> = std::fs::read_to_string("inputs.txt").unwrap().lines()
        .map(|s| s.split_whitespace().map(|x| x.parse().unwrap()).collect()).collect();
    for count in [1, 2, 3, 7, 64, u32::MAX as u64] {
        for index in [0, count / 2, count - 1, count] {
            for free in [i64::MIN, -5, -1, 0, 1, 5, i64::MAX] {
                for reverse in 0..=1 {
                    cases.insert(vec![0, free as u64, index, count, reverse]);
                }
            }
        }
    }
    let mut seed = 139u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    for _ in 0..512 {
        let count = (next() >> 32).max(1);
        cases.insert(vec![0, next(), next() % (count + 1), count, next() >> 63]);
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create("axes.bin").unwrap());
    for row in cases {
        let [tag, free, index, count, reverse] = row[..] else { panic!("bad prefix") };
        assert!(tag == 0 && index <= count && count <= u32::MAX as u64);
        let answer = alignment::share_prefix(free as i64, index as usize, count as usize, reverse != 0);
        for v in row.into_iter().chain([answer as u64]) {
            out.write_all(&v.to_le_bytes()).unwrap();
        }
    }
    out.flush().unwrap();
}
