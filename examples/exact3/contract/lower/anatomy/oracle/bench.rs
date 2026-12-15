#[cfg(bench_run)]
extern crate bindings;

fn bench(f: &Folding) {
    use std::{hint::black_box, time::Instant};
    let (t, e, n, keys) = project(f, "0");
    let mut stack = vec![0; keys.len()];
    let mut out = vec![0; keys.len()];
    let rust = || reach(black_box(f), "0");
    let mut k = || {
        let count = bindings::ffi::cl_anatomy_slot_reach(&t, &e, n, &mut stack, &mut out).unwrap();
        out[..count as usize]
            .iter()
            .map(|i| keys[*i as usize].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(rust(), k());
    let time = |call: &mut dyn FnMut() -> Vec<String>| {
        let start = Instant::now();
        for _ in 0..10000 {
            black_box(call());
        }
        start.elapsed().as_nanos()
    };
    for i in 0..7 {
        let mut r = rust;
        let (a, b) = if i % 2 == 0 {
            (time(&mut r), time(&mut k))
        } else {
            let b = time(&mut k);
            (time(&mut r), b)
        };
        println!("reach16,10000,{a},{b}");
    }
}
