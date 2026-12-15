include!("narrowabi/narrow.rs");
use std::{hint::black_box, time::Instant};
fn main() {
    let cases = include!("fixtures.rs");
    for s in cases {
        assert_eq!(
            ffi::plan_is_portable_asset_path(s.as_bytes()).unwrap(),
            exact_plan::is_portable_asset_path(s)
        );
    }
    let measure = |arm: usize| {
        let start = Instant::now();
        let mut total = 0;
        for _ in 0..10000 {
            for text in black_box(&cases) {
                let s = black_box(*text);
                total += if arm == 1 {
                    ffi::plan_is_portable_asset_path(s.as_bytes()).unwrap()
                } else if arm == 3 {
                    exact_plan::is_portable_asset_path(
                        std::str::from_utf8(black_box(s.as_bytes())).unwrap(),
                    )
                } else {
                    exact_plan::is_portable_asset_path(s)
                } as usize;
            }
        }
        assert_eq!(black_box(total), 10000);
        start.elapsed().as_nanos()
    };
    println!("round,rust_ns,k_ns,rust_control_ns,rust_utf8_ns");
    for i in 0..18 {
        let mut t = [0; 4];
        for j in 0..4 {
            let idx = (i + j) % 4;
            t[idx] = measure(idx);
        }
        if i >= 3 {
            println!("{},{},{},{},{}", i - 2, t[0], t[1], t[2], t[3]);
        }
    }
}
