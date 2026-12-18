//! @ref LLP 0049.017.009.000#revised-experiment
use std::hint::black_box;
mod samples;
include!("calls.rs");
const NONE: u64 = 1 << 32;
type Call = fn(&[u32], &mut [u32], u32) -> u64;

#[cfg_attr(not(permit_inline), inline(never))]
fn checked(s: &[u32], d: &mut [u32]) -> usize {
    if s.len() > d.len() {
        return s.len();
    }
    for (i, &x) in s.iter().enumerate() {
        if x == 0 {
            return s.len() - i;
        }
        d[i] = x;
    }
    0
}

#[cfg_attr(not(permit_inline), inline(never))]
fn split<const A: bool>(s: &[u32], d: &mut [u32], k: u32) -> usize {
    let cut = k as usize;
    if s.len() > d.len() || cut > s.len() {
        return 0;
    }
    if A {
        let r = checked(&s[..cut], &mut d[..cut]);
        if r > 0 {
            return cut - r;
        }
        s.len() - checked(&s[cut..], &mut d[cut..])
    } else {
        s.len() - checked(s, d)
    }
}

fn rust<const A: bool, const LAST: bool>(s: &[u32], d: &mut [u32], k: u32) -> u64 {
    if LAST {
        if s.len() > d.len() {
            return NONE;
        }
        if k as usize > s.len() {
            return NONE + 1;
        }
        if s.is_empty() {
            return NONE + 2;
        }
    }
    let n = split::<A>(s, d, k);
    if !LAST {
        n as u64
    } else if n == 0 {
        NONE + 3
    } else {
        d[n - 1] as u64
    }
}

fn fused<const LAST: bool>(s: &[u32], d: &mut [u32], k: u32) -> u64 {
    if s.len() > d.len() {
        return if LAST { NONE } else { 0 };
    }
    if k as usize > s.len() {
        return if LAST { NONE + 1 } else { 0 };
    }
    if s.is_empty() {
        return if LAST { NONE + 2 } else { 0 };
    }
    let mut value = if LAST { NONE + 3 } else { 0 };
    for (&x, y) in s.iter().zip(d) {
        if x == 0 {
            break;
        }
        *y = x;
        value = if LAST { x as u64 } else { value + 1 };
    }
    value
}

fn words(x: &str) -> Vec<u32> {
    x.trim_matches(['[', ']'])
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect()
}

fn main() {
    for (name, calls) in [("split", SPLIT), ("last", LAST)] {
        let fixtures = std::fs::read_to_string(name).unwrap();
        for row in fixtures.lines() {
            let t: Vec<_> = row.split_whitespace().collect();
            let (s, d, k, n, out) = (
                words(t[0]),
                words(t[1]),
                t[2].parse().unwrap(),
                t[4].parse::<u64>().unwrap(),
                words(t[5]),
            );
            for f in calls {
                let mut buf = d.clone();
                buf.push(123456);
                assert_eq!(f(&s, &mut buf[..d.len()], k), n);
                assert_eq!(&buf[..d.len()], out);
                assert_eq!(buf[d.len()], 123456);
            }
        }
        eprintln!("{name} {} oracle cases per path", fixtures.lines().count());
        for len in [8, 4096] {
            for mode in ["full", "stop"] {
                let mut s: Vec<_> = (1..=len as u32).collect();
                if mode == "stop" {
                    s[1] = 0
                }
                let mut dst = vec![77; len];
                let reps = if mode == "stop" || len == 8 {
                    250000
                } else {
                    1200
                };
                samples::paired(
                    &format!("{name}-{len}-{mode}"),
                    reps,
                    ["ia", "ia2", "la", "ra", "ib", "lb", "rb", "tuned"],
                    |j| {
                        let f = black_box(calls[j]);
                        black_box(f(black_box(&s), black_box(&mut dst), (len / 2) as u32));
                        black_box(&dst);
                    },
                );
            }
        }
    }
}
