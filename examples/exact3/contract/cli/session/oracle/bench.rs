use contract::CompileSession;
use std::collections::BTreeMap;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::sync::Arc;
mod session_bindings {
    pub use super::ffi;
}
include!("adapter/views.rs");
#[cfg(meter)]
include!("meter.rs");
use std::time::Instant;
include!(concat!(env!("TMPDIR"), "/abi/session.rs"));

const INPUT: [u32; 16] = [3, 1, 0, 4, 2, 0, 2, 1, 4, 2, 2, 0, 1, 0, 1, 2];
const NAMES: [&str; 5] = [
    "app.contract",
    "helper.contract",
    "items.json",
    "mark.contract",
    "screen_42.contract",
];
const TURNS: usize = 10000;

fn finish(a: &mut [u32], start: usize, n: usize) -> usize {
    let mut count = start;
    for i in start..n {
        let x = a[i];
        let mut lo = start;
        let mut hi = count;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if a[mid] < x { lo = mid + 1 } else { hi = mid }
        }
        if lo < count && a[lo] == x {
            continue;
        }
        for j in (lo..count).rev() {
            a[j + 1] = a[j]
        }
        a[lo] = x;
        count += 1;
    }
    count
}

fn measure(which: u32, turns: usize) -> u128 {
    let mut s = CompileSession::new();
    let begin = Instant::now();
    for _ in 0..turns {
        let input = black_box(INPUT);
        let mut a = [0; 16];
        let mut n = 0;
        if which >= 2 {
            let (inner, outer) = if which == 3 {
                let mut paths = Observations::default();
                let first = paths.begin();
                for &i in &input[..8] {
                    paths.record(Path::new(NAMES[i as usize]));
                }
                let second = paths.begin();
                for &i in &input[8..] {
                    paths.record(Path::new(NAMES[i as usize]));
                }
                let inner = paths.finish(second);
                (inner, paths.finish(first))
            } else {
                s.observe_source_paths(|s| {
                    for &i in &input[..8] {
                        s.record_input_lookup(Path::new(NAMES[i as usize]));
                    }
                    s.observe_source_paths(|s| {
                        for &i in &input[8..] {
                            s.record_input_lookup(Path::new(NAMES[i as usize]));
                        }
                    })
                    .1
                })
            };
            for (paths, expected) in [(&inner, &[0, 1, 2, 4][..]), (&outer, &[0, 1, 2, 3, 4][..])] {
                for (i, p) in paths.iter().enumerate() {
                    a[i] = NAMES.iter().position(|q| Path::new(q) == p).unwrap() as u32;
                }
                assert_eq!(black_box(&a[..paths.len()]), expected);
            }
        } else {
            for i in input {
                if which == 1 {
                    n = ffi::cli_compile_session_record_input_lookup(&mut a, n, i, true).unwrap();
                } else {
                    a[n as usize] = i;
                    n += 1;
                }
            }
            for (start, expected) in [(8, &[0, 1, 2, 4][..]), (0, &[0, 1, 2, 3, 4][..])] {
                n = if which == 1 {
                    ffi::cli_compile_session_observe_source_paths(&mut a, start, n).unwrap()
                } else {
                    finish(&mut a, start as usize, n as usize) as u32
                };
                assert_eq!(black_box(&a[start as usize..n as usize]), expected);
            }
        }
    }
    begin.elapsed().as_nanos()
}
#[cfg(not(meter))]
fn main() {
    for i in 0..4 {
        black_box(measure(i, TURNS));
    }
    println!("nested_16_turns,rust_ns,k_ns,rust_control_ns,shipping_with_paths_ns,k_with_paths_ns");
    for i in 0..11 {
        let mut t = [0; 5];
        for k in 0..5 {
            let j = if i % 2 == 0 { k } else { 4 - k };
            t[j] = measure([0, 1, 0, 2, 3][j], TURNS);
        }
        println!("{TURNS},{},{},{},{},{}", t[0], t[1], t[2], t[3], t[4]);
    }
}
