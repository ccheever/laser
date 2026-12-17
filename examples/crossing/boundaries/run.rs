//! @ref LLP 0049.010#criteria-for-a-useful-result — one transaction
//! across three boundaries. Include failed requests and offset buffers.
use std::{hint::black_box, time::Instant};
type Entry = fn(&mut [u32], &[u64], u32, u32) -> u64;
include!("arms.rs");

struct Validated<'a>(&'a [u32]);
impl<'a> Validated<'a> {
    fn new(keys: &'a [u32]) -> Option<Self> {
        (keys.iter().fold(0, |v, &k| v | k) < 256).then_some(Self(keys))
    }
    fn sum(&self) -> u64 {
        self.0.iter().map(|&x| u64::from(x as u8)).sum()
    }
}

fn advance(data: &mut [u32], delta: u32) -> u64 {
    let mut total = 0;
    for x in data {
        *x = x.wrapping_add(delta);
        total += u64::from(*x);
    }
    total
}
fn count(words: &[u64]) -> u64 {
    words[..4].iter().map(|v| u64::from(v.count_ones())).sum()
}

#[inline(never)]
fn boundary(data: &mut [u32], delta: u32) -> u64 {
    advance(data, delta)
}
#[inline(never)]
fn length(words: &[u64]) -> u64 {
    count(words)
}
#[inline(never)]
fn pick(cut: u32, limit: u32) -> u32 {
    assert!(cut <= limit);
    cut
}

fn rust<const SEPARATE: bool>(buf: &mut [u32], words: &[u64], cut: u32, delta: u32) -> u64 {
    compare::<SEPARATE, false>(buf, words, cut, delta)
}

fn compare<const SEPARATE: bool, const KEEP_PASSES: bool>(
    buf: &mut [u32],
    words: &[u64],
    cut: u32,
    delta: u32,
) -> u64 {
    let n = u32::try_from(buf.len()).unwrap();
    if cut > n || words.len() < 4 {
        return 0;
    }
    let k = if SEPARATE { pick(cut, n) } else { cut };
    let (keys, data) = buf.split_at_mut(k as usize);
    if !SEPARATE && !KEEP_PASSES {
        let (mut bits, mut sum) = (0u32, 0u64);
        for &x in keys.iter() {
            bits |= x;
            sum += u64::from(x);
        }
        if bits >= 256 {
            return 0;
        }
        return sum
            .wrapping_add(advance(data, delta))
            .wrapping_add(count(words));
    }
    let Some(prefix) = Validated::new(keys) else {
        return 0;
    };
    let (tail, bits) = if SEPARATE {
        (boundary(data, delta), length(words))
    } else {
        (advance(data, delta), count(words))
    };
    tail.wrapping_add(prefix.sum()).wrapping_add(bits)
}

// Independent loop. Count bits individually, reject before any mutation,
// and sum the whole final buffer using a wider accumulator.
fn oracle(buf: &mut [u32], words: &[u64], cut: u32, delta: u32) -> u64 {
    let k = cut as usize;
    if k > buf.len() || words.len() < 4 || buf[..k].iter().any(|&x| x > 255) {
        return 0;
    }
    let mut sum = 0u128;
    for (i, v) in buf.iter_mut().enumerate() {
        if i >= k {
            *v = (u64::from(*v) + u64::from(delta)) as u32;
        }
        sum += u128::from(*v);
    }
    for &v in &words[..4] {
        for j in 0..64 {
            sum += u128::from((v >> j) & 1);
        }
    }
    sum as u64
}

fn check() {
    let mut seed = 213781211u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for trial in 0..10000 {
        let n = if trial % 50 == 0 {
            4096
        } else {
            (next() % 130) as usize
        };
        let cut = match trial % 11 {
            0 => 0,
            1 => n as u32,
            2 => u32::MAX,
            _ => (next() % (n + 2) as u64) as u32,
        };
        let k = (cut as usize).min(n);
        let start = 1 + next() as usize % 16;
        let mut v: Vec<_> = (0..start + n + 2).map(|_| next() as u32).collect();
        for x in &mut v[start..start + k] {
            *x &= 255;
        }
        if k > 0 && trial % 3 == 0 {
            v[start + next() as usize % k] |= 256;
        }
        let delta = if trial % 7 == 0 {
            u32::MAX
        } else {
            next() as u32
        };
        let words: Vec<_> = (0..next() % 9).map(|_| next()).collect();
        let mut expected = v.clone();
        let want = oracle(&mut expected[start..start + n], &words, cut, delta);
        for &(arm, call) in ARMS {
            let mut buf = v.clone();
            let got = call(&mut buf[start..start + n], &words, cut, delta);
            assert_eq!(got, want, "{arm} {trial}");
            assert_eq!(buf, expected, "{arm} {trial}");
        }
    }
    println!("10000 matching transactions per arm");
}

fn main() {
    let Some(arg) = std::env::args().nth(1) else {
        check();
        return;
    };
    let id: usize = arg.parse().unwrap();
    // A single allocation and the same offset for each paired comparison.
    let mut buf = vec![0u32; 65536 + 32];
    let words = [u64::MAX, 1, 7, 0x987654321, 0, 11, 20, 34, 62, 19, 113, 0];
    let off = (id * 13 + id / 3 * 7) % 16;
    let words = &words[(id * 5) % 8..][..4];
    for (n, case) in [
        (64, "valid"),
        (4096, "valid"),
        (65536, "valid"),
        (4096, "first"),
        (4096, "last"),
    ] {
        let k = n / 2;
        let input: Vec<_> = (0..n)
            .map(|i| {
                if (case == "first" && i == 0) || (case == "last" && i == k - 1) {
                    256
                } else {
                    (i as u32 * 47) & 255
                }
            })
            .collect();
        let data = &mut buf[off..off + n];
        let mut previous = None;
        for i in 0..ARMS.len() {
            let index = (id / 2 + if id % 2 == 0 { i } else { ARMS.len() - 1 - i }) % ARMS.len();
            let (arm, call) = ARMS[index];
            data.copy_from_slice(&input);
            for _ in 0..(200000 / n) {
                black_box(black_box(call)(data, words, k as u32, 3));
            }
            data.copy_from_slice(&input);
            let reps = 4_000_000 / n;
            let mut digest = 0u64;
            let begin = Instant::now();
            for i in 0..reps {
                let r = black_box(call)(data, words, k as u32, i as u32 + 3);
                digest = digest.wrapping_add(black_box(r));
            }
            let ns = begin.elapsed().as_nanos() as f64 / reps as f64;
            if let Some((answer, old)) = previous.replace((digest, data.to_vec())) {
                assert_eq!(digest, answer);
                assert_eq!(old, data);
            }
            println!(
                "{id},{case},{n},{arm},{},{ns:.3}",
                data.as_ptr() as usize % 64
            );
        }
    }
}
