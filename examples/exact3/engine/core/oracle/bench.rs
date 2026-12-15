use exact_core::window2d::Window2D;
use std::{hint::black_box, time::Instant};

mod k {
    include!(env!("CORE_BINDINGS"));
}

fn original(ops: &[u32]) -> u64 {
    let mut w = Window2D::new(100000, 100, 1, 1).unwrap();
    let mut digest = 1u64;
    let mut mix = |value: u64| {
        digest = (digest ^ value).wrapping_mul(1099511628211);
    };
    for q in ops.chunks_exact(4) {
        let d = w.scroll_step(q[0]..q[1], q[2]..q[3]).unwrap();
        mix(w.version());
        mix(w.realized_count() as u64);
        if d.woke_engine {
            mix(1);
        }
        mix(d.entered.len() as u64);
        mix(d.left.len() as u64);
        for &(xy, id) in d.entered.iter().chain(&d.left) {
            mix((u64::from(xy.row) << 32) | u64::from(xy.col));
            mix(id.0);
        }
    }
    digest
}

fn trial(ops: &[u32]) -> u64 {
    k::core_scroll_bench(ops).unwrap()
}

#[cfg(memory)]
unsafe extern "C" {
    fn begin();
    fn report();
}

fn main() {
    let mut ops = Vec::new();
    for i in 0..256 {
        let r = 10 + i;
        let c = 5 + (i % 40);
        let y = 5 + ((i + 1) % 40);
        for (row, col) in [(r, c), (r + 1, c), (r + 1, y), (r + 1, y)] {
            ops.extend([row, row + 10, col, col + 5]);
        }
    }
    let expected = original(&ops);
    assert_eq!(trial(&ops), expected);
    println!("checksum {expected}");
    let fns: [fn(&[u32]) -> u64; 3] = [original, trial, original];
    #[cfg(memory)]
    for f in &fns[..2] {
        unsafe {
            begin();
        }
        let got = f(black_box(&ops));
        unsafe {
            report();
        }
        assert_eq!(got, expected);
    }
    if cfg!(memory) {
        return;
    }
    println!("pair,rust_ns,k_ns,control_ns");
    for i in 0..13 {
        let mut times = [0; 3];
        for j in if i % 2 == 0 { [0, 1, 2] } else { [2, 1, 0] } {
            let start = Instant::now();
            let got = fns[j](black_box(&ops));
            times[j] = start.elapsed().as_nanos();
            assert_eq!(got, expected);
        }
        println!("{i},{},{},{}", times[0], times[1], times[2]);
    }
}
