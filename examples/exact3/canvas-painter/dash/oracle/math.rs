// The private observer returns libm's answer. The pinned public crate
// still executes separately with std, as in the original differential.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use dash_math as k;

struct Stats {
    calls: AtomicU64,
    differences: AtomicU64,
    max_ulp: AtomicU64,
}

static STATS: [Stats; 3] = [const {
    Stats {
        calls: AtomicU64::new(0),
        differences: AtomicU64::new(0),
        max_ulp: AtomicU64::new(0),
    }
}; 3];

fn compare(i: usize, k: u64, reference: u64, system: u64) {
    let nan = |bits: u64| {
        if i == 1 {
            f64::from_bits(bits).is_nan()
        } else {
            f32::from_bits(u32::try_from(bits).unwrap()).is_nan()
        }
    };
    if nan(reference) {
        assert!(nan(k) && nan(system));
    } else {
        assert_eq!(k, reference);
    }
    let s = &STATS[i];
    s.calls.fetch_add(1, Relaxed);
    // Square roots and the reduced remainders in these tests are nonnegative.
    if !nan(reference) && system != reference {
        s.differences.fetch_add(1, Relaxed);
        s.max_ulp.fetch_max(system.abs_diff(reference), Relaxed);
    }
}

pub fn sqrtf(x: f32) -> f32 {
    let v = libm::sqrtf(x);
    compare(
        0,
        k::base_sqrtf(x.to_bits()).unwrap().into(),
        v.to_bits().into(),
        x.sqrt().to_bits().into(),
    );
    v
}

pub fn sqrt(x: f64) -> f64 {
    let v = libm::sqrt(x);
    compare(
        1,
        k::base_sqrt(x.to_bits()).unwrap(),
        v.to_bits(),
        x.sqrt().to_bits(),
    );
    v
}

pub fn fmodf(x: f32, y: f32) -> f32 {
    let v = libm::fmodf(x, y);
    compare(
        2,
        k::base_fmodf(x.to_bits(), y.to_bits()).unwrap().into(),
        v.to_bits().into(),
        (x % y).to_bits().into(),
    );
    v
}

pub fn report() {
    use std::io::Write;
    let mut f = std::fs::File::create("math.tsv").unwrap();
    for (name, s) in ["sqrtf", "sqrt", "fmodf"].iter().zip(&STATS) {
        writeln!(
            f,
            "{}\t{}\t{}\t{}",
            name,
            s.calls.load(Relaxed),
            s.differences.load(Relaxed),
            s.max_ulp.load(Relaxed)
        )
        .unwrap();
    }
}
