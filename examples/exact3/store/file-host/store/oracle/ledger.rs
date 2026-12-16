// Compare the unmodified web-host debt methods with the actual file-host
// replacement. The scratch driver appends a read-only snapshot to each.
#![allow(dead_code, unused_imports)]
extern crate self as exact_store_api;
extern crate self as exact_store_web;
mod api;
pub use api::*;
include!("pace.rs");
pub struct Options {
    replay_bytes: u64,
    replay_entries: u64,
}
mod pool {
    pub const UNIT: usize = 4096;
}
mod original;
mod candidate;
mod fh_k;

fn next(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *seed >> 16
}

fn main() {
    let mut seed = 0x21d8773a4107e15;
    let mut rows = 0;
    let mut batches = 0;
    // Preserve every generated history. Add a deterministic range, free
    // maintenance and subsequent charge to exercise both sides of ahead.
    for history in 0..=62_500 {
        let ahead = history == 62_500;
        let key = 1 + next(&mut seed) % 64;
        let value = next(&mut seed) % 1025;
        let other = 1 + next(&mut seed) % 64;
        let batch = Batch::new([
            Operation::Delete(vec![1; key as usize]),
            Operation::Put(vec![1; key as usize], vec![3; value as usize]),
            Operation::Delete(vec![2; other as usize]),
        ]).unwrap();
        let options = Options {
            replay_bytes: [0, 1, 4096, 1 << 20, 3 << 20, u64::MAX][history % 6],
            replay_entries: [0, 2, 1024, 24576, u64::MAX][history % 5],
        };
        let share = original::share(&batch, &options);
        assert_eq!(candidate::share(&batch, &options), share,
                   "ledger differs on share {history} {key} {value} {other}");
        batches += 1;
        let mut a = original::Debt::default();
        let mut b = candidate::Debt::default();
        let mut p = Pace::default();
        for i in 0..16 {
            let n = next(&mut seed);
            let op = match i {
                0 => 1,
                1 | 4 | 7 | 12 => 2,
                2 | 9 => 3,
                6 => 4,
                3 | 5 | 8 | 10 => 5,
                _ => 2 + n % 4,
            };
            p.held = [0, 1, 43690, 43691, 54613, 54614, 65535, 65536, n % 65537]
                [(history + i) % 9];
            p.owes = n & 4 != 0;
            let size = [0, 11534335, 11534336, 11534337, n % (1 << 36)][(history + i) % 5];
            let op = if ahead && i < 4 { [1, 4, 5, 2][i] } else { op };
            let (x, y) = match op {
                1 => {
                    if ahead { p = Pace::default(); }
                    a.open(p, size);
                    b.open(p, size);
                    (size, 0)
                }
                2 => {
                    p.added += [0, 1, 65536, 65537, n % (1 << 20)][(history + i) % 5];
                    p.shared += next(&mut seed) % 70000;
                    p.maintained += next(&mut seed) % 16384;
                    let bytes = [0, 1, 4095, 4096, 4097, 65536][(history + i) % 6];
                    if ahead && i == 3 {
                        p.maintained = 4097;
                        p.added = 4096;
                        p.shared = 1;
                    }
                    a.charge(p, size, bytes);
                    b.charge(p, size, bytes);
                    (size, bytes as u64)
                }
                3 => {
                    a.refuse(p, size, share);
                    b.refuse(p, size, share);
                    (size, share)
                }
                4 => {
                    let owed = if ahead && i == 1 {
                        p.owes = true;
                        p.held = 0;
                        false
                    } else {
                        n & 8 != 0
                    };
                    a.read(owed, p);
                    b.read(owed, p);
                    (u64::from(owed), 0)
                }
                _ => {
                    p.maintained += [0, 4095, 4096, 4097, n % 65536][(history+i) % 5];
                    let m = (n >> 4) % 3;
                    let step = (n >> 9) % 3;
                    let (m, step) = if ahead && i == 2 {
                        p.maintained = 4097;
                        p.held = 0;
                        p.owes = true;
                        (2, 0)
                    } else {
                        (m, step)
                    };
                    let more = [None, Some(false), Some(true)][m as usize];
                    let reason = [None, Some(&Refusal::Busy), Some(&Refusal::Full)][step as usize];
                    a.pay(p, more, reason);
                    b.pay(p, more, reason);
                    (m, step)
                }
            };
            let input = [op, p.added, p.shared, p.maintained, p.held, u64::from(p.owes), x, y];
            let expected = a.words();
            assert_eq!(b.words(), expected, "ledger differs at {history}/{i} {input:?}");
            let answers = [a.owed() as u64, a.state(0) as u64, a.state(4096) as u64, a.state(4097) as u64];
            assert_eq!([b.owed() as u64, b.state(0) as u64, b.state(4096) as u64, b.state(4097) as u64],
                       answers, "ledger differs on query {history}/{i} {input:?}");
            if ahead && i == 2 { assert_eq!(expected[8], 2048); }
            if ahead && i == 3 { assert_eq!(expected[8], 0); }
            if history < 32 || ahead {
                let batch = [key, value, other, options.replay_bytes, options.replay_entries, share];
                let words = input.iter().chain(expected.iter()).chain(answers.iter()).chain(batch.iter());
                println!("{}", words.map(u64::to_string).collect::<Vec<_>>().join(" "));
            }
            rows += 1;
        }
    }
    println!("{rows} {batches}");
}
