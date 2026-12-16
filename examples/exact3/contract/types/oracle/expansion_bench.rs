use contract_syntax::{inline, parse_source};
use std::{hint::black_box, time::Instant};
include!("meter.rs");
include!("abi/timed.rs");

fn rust(src: &str, expected: &[u8], instances: u32, faults: u32) -> bool {
    let file = parse_source(src, 47).unwrap();
    if !inline::calls::ambiguous(&file).is_empty() {
        return false;
    }
    let (view, errors) = inline::expand_checked_for_verification(&file);
    if errors.len() != faults as usize || view.instances.len() != instances as usize
        || view.root.view.len() != 1 || !view.unexpanded.is_empty()
    {
        return false;
    }
    for (i, row) in view.instances.iter().enumerate() {
        if row.span.is_some() || (i > 0 && (row.parent != Some(0) || row.component != "Child")) {
            return false;
        }
    }
    let mut left = expected;
    for error in &errors {
        for text in [error.id, &error.message] {
            let Some(rest) = left.strip_prefix(text.as_bytes()).and_then(|s| s.strip_prefix(&[0])) else {
                return false;
            };
            left = rest;
        }
        let s = error.span;
        for n in [s.line, s.col, s.end_col, s.source_id] {
            let Some(rest) = left.strip_prefix(&n.to_le_bytes()) else { return false };
            left = rest;
        }
    }
    left.is_empty()
}

fn laser(src: &str, expected: &[u8], instances: u32, faults: u32) -> bool {
    let mut scratch = [0u64; 4096];
    ffi::ct_compare_expansion(src.as_bytes(), expected, instances, faults, &mut scratch).unwrap()
}

fn main() {
    let cases: [(&str, &[u8], u32, u32); 2] = [
        (include_str!("plain.source"), include_bytes!("plain.errors"), 2, 0),
        (include_str!("mixed.source"), include_bytes!("mixed.errors"), 1, 2),
    ];
    let args: Vec<_> = std::env::args().collect();
    let (src, errors, instances, faults) = cases[args[1].parse::<usize>().unwrap()];
    let arms: [fn(&str, &[u8], u32, u32) -> bool; 3] = [rust, rust, laser];
    if let Some(arm) = args.get(2) {
        let f = arms[arm.parse::<usize>().unwrap()];
        for _ in 0..256 {
            assert!(f(black_box(src), black_box(errors), instances, faults));
        }
        return;
    }
    for i in 0..if cfg!(trace) { 1 } else { 24 } {
        let mut samples = [0; 3];
        for j in 0..3 {
            let at = (i + j) % 3;
            let f = black_box(arms[at]);
            #[cfg(trace)]
            let before = trace::snapshot();
            let start = Instant::now();
            for _ in 0..if cfg!(trace) { 1 } else { 64 } {
                assert!(f(black_box(src), black_box(errors), instances, faults));
            }
            samples[at] = start.elapsed().as_nanos();
            #[cfg(trace)]
            {
                let after = trace::snapshot();
                println!("Rust allocator arm {at} requests {} bytes {}", after.0-before.0, after.1-before.1);
            }
        }
        if i >= 3 {
            println!("{} {} {}", samples[0], samples[1], samples[2]);
        }
    }
}
