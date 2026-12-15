// Private methods are compiled from the same files as the stock crate.
// The observation build supplies only arguments, never expected answers.
#![allow(dead_code)]
extern crate exact_layout_flex;
mod alignment {
    include!(concat!(env!("RUST_TREE"), "/layout/flex/src/alignment.rs"));
}

mod distribution;
mod integral;
#[cfg(exact_core_no_std)]
mod no_std_prelude {}
mod packing;
mod geometry {
    pub type U = exact_layout_unit::LayoutUnit;
    pub const ZERO: U = U::ZERO;
}
mod stock {
    include!(concat!(env!("TMPDIR"), "/stock.rs"));
    impl Resolution {
        pub fn remainder(&self) -> i64 {
            self.shares.remaining
        }
    }
}
use alignment::{cross_offset, cross_packing, share_prefix, Packing};
use packing::*;
use std::collections::BTreeSet;
use std::io::Write;

fn main() {
    let mut cases: BTreeSet<Vec<u64>> = std::fs::read_to_string("inputs.txt")
        .unwrap()
        .lines()
        .map(|s| s.split_whitespace().map(|x| x.parse().unwrap()).collect())
        .collect();
    let dist = cases.split_off(&vec![7]);
    distribution::write(dist);
    integral::write();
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
    for reverse in 0..=1 {
        for (kind, len) in [(1, 10), (2, 12), (3, 9)] {
            for key in 0..len {
                cases.insert(vec![kind, key, 0, 0, reverse]);
                if kind == 3 {
                    for free in [i64::MIN, -5, 0, 5, i64::MAX] {
                        cases.insert(vec![6, free as u64, key, 0, reverse]);
                    }
                }
            }
        }
        for pack in [0, 1, 2, 3, 4, 5, 10, 11, 12, 13] {
            for flex_reverse in 0..=1 {
                cases.insert(vec![5, pack, flex_reverse, 0, reverse]);
            }
            for free in [i64::MIN, -5, 0, 1, 5, 19, i64::MAX] {
                for n in [1, 2, 7, u32::MAX as u64] {
                    for i in [0, n / 2, n - 1] {
                        cases.insert(vec![4, free as u64, i, n, pack]);
                    }
                }
            }
            for _ in 0..16 {
                let n = (next() >> 32).max(1);
                cases.insert(vec![4, next(), next() % n, n, pack]);
            }
        }
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create("axes.bin").unwrap());
    for row in cases {
        let [kind, a, b, c, d] = row[..] else {
            panic!("bad axis vector")
        };
        let (i, n, r) = (b as usize, c as usize, d != 0);
        assert!(b <= u32::MAX as u64 && c <= u32::MAX as u64);
        let answer = match kind {
            0 => share_prefix(a as i64, i, n, r) as u64,
            1 => tag(Packing::justify(justify(a as usize), r)),
            2 => tag(Packing::lines(lines(a as usize), r)),
            3 => tag(cross_packing(cross(a as usize), r)),
            4 => packing(d).before(i, n, a as i64) as u64,
            5 => packing(a).static_alignment(b != 0, r) as u64,
            6 => cross_offset(cross(i), r, a as i64) as u64,
            _ => unreachable!(),
        };
        for v in row.into_iter().chain([answer]) {
            out.write_all(&v.to_le_bytes()).unwrap();
        }
    }
    out.flush().unwrap();
}
