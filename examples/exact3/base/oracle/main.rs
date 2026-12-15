use std::{hint::black_box as bb, time::Instant};

include!(env!("BASE_BINDINGS"));
use ffi::*;
include!(env!("BASE_CASES"));

include!("seed.rs");

fn bench<T: Eq + std::fmt::Debug>(
    name: &str,
    n: u32,
    mut k: impl FnMut() -> T,
    mut r: impl FnMut() -> T,
) {
    if std::env::var_os("BASE_BENCH").is_none() {
        return;
    }
    let run = |f: &mut dyn FnMut() -> T| {
        let t = Instant::now();
        for _ in 0..n {
            bb(f());
        }
        t.elapsed().as_nanos()
    };
    assert_eq!(k(), r());
    run(&mut k);
    run(&mut r);
    for i in 0..9 {
        let (a, b) = if i % 2 == 0 {
            (run(&mut k), run(&mut r))
        } else {
            let b = run(&mut r);
            (run(&mut k), b)
        };
        let c = run(&mut r);
        assert_eq!(k(), r());
        println!("{name},{n},{a},{b},{c}");
    }
}
