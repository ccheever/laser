#[path = "abi/termination.rs"]
mod k;
use std::{hint::black_box, time::Instant};

#[inline(never)]
fn rust(f: &[u8], steps: &[u64], rows: &[u64], maxima: &[u32], dst: &mut [u64]) -> bool {
    if dst.len() < 8 || steps.len() != f.len() || rows.len() != f.len() {
        return false;
    }
    let mut report = [17, 0, 31, 0, 0, 0, 0, 21];
    for (i, &tag) in f.iter().enumerate() {
        if tag > 15 {
            return false;
        }
        if tag & 1 != 0 || steps[i] != 0 {
            report[1] += 1;
        }
        if tag & 1 == 0 && steps[i] <= 65536 {
            report[4] = report[4].max(steps[i]);
        }
        if tag & 12 == 12 {
            report[3] += 1;
            if tag & 2 == 0 {
                report[5] = report[5].max(rows[i]);
            }
        }
    }
    report[6] = maxima.iter().filter(|&&n| n > 0).count() as u64;
    dst[..8].copy_from_slice(&report);
    true
}

fn main() {
    let mut seed = 143u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed >> 16
    };
    let n = 4096;
    let flags: Vec<_> = (0..n).map(|_| (next() % 16) as u8).collect();
    let steps: Vec<_> = (0..n).map(|_| next() % 70000).collect();
    let rows: Vec<_> = (0..n).map(|_| next()).collect();
    let maxima: Vec<_> = (0..n).map(|_| (next() % 4) as u32).collect();
    let mut expected = [0; 8];
    assert!(rust(&flags, &steps, &rows, &maxima, &mut expected));
    let time = |laser| {
        let mut dst = [0; 8];
        let start = Instant::now();
        for _ in 0..500 {
            let (f, s, r, m) = black_box((&flags, &steps, &rows, &maxima));
            let ok = if laser {
                k::cli_termination_summary(f, s, r, m, 31, 17, 21, &mut dst).unwrap()
            } else {
                rust(f, s, r, m, &mut dst)
            };
            assert!(ok);
            assert_eq!(black_box(dst), expected);
        }
        start.elapsed().as_nanos()
    };
    time(true);
    time(false);
    println!("termination_4096,rust_ns,k_ns,control_ns");
    for i in 0..21 {
        let a = time(i % 2 == 1);
        let b = time(i % 2 == 0);
        let (rust, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
        println!("{i},{rust},{k},{}", time(false));
    }
}
