use contract::CompileSession;
use std::collections::BTreeMap;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
mod session_bindings {
    pub use super::ffi;
}
include!(concat!(env!("TMPDIR"), "/abi/session.rs"));
include!("adapter/views.rs");

fn sample(input: &[PathBuf], port: bool) -> (Vec<PathBuf>, u128) {
    let mut session = CompileSession::new();
    let mut paths = Observations::default();
    let begin = Instant::now();
    let result = if port {
        let frame = paths.begin();
        for p in input {
            paths.record(p);
        }
        paths.finish(frame)
    } else {
        session
            .observe_source_paths(|s| {
                for p in input {
                    s.record_input_lookup(p);
                }
            })
            .1
    };
    (black_box(result), begin.elapsed().as_nanos())
}

fn main() {
    println!("pattern,count,pair,shipping_ns,k_ns");
    for n in [20000, 40000, 80000] {
        let mut input = (0..n)
            .rev()
            .map(|i| PathBuf::from(format!("/work/{i:08}.contract")))
            .collect::<Vec<_>>();
        let expected = input.iter().rev().cloned().collect::<Vec<_>>();
        for pattern in ["descending", "mixed"] {
            if pattern == "mixed" {
                let mut seed = 1u32;
                for i in (1..n).rev() {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    input.swap(i, seed as usize % (i + 1));
                }
            }
            for i in 0..12 {
                let mut ns = [0; 2];
                for k in [i % 2 == 1, i % 2 == 0] {
                    let (result, t) = sample(black_box(&input), k);
                    assert_eq!(result, expected);
                    ns[k as usize] = t;
                }
                if i != 0 {
                    println!("{pattern},{n},{i},{},{}", ns[0], ns[1]);
                }
            }
        }
    }
}
