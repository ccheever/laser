// Only the second Rust observer links this module. Count the arguments of
// the real plane search, including repeated calls, without changing its inputs.
use hu_bindings as k;
use std::cell::RefCell;
use std::collections::BTreeMap;

thread_local! {
    static ULP: RefCell<[BTreeMap<u64, u64>; 2]> = RefCell::new(Default::default());
}

fn compare(slot: usize, x: f64, expected: f64, platform: f64, got: f64) -> f64 {
    if expected.is_nan() {
        assert!(got.is_nan() && platform.is_nan());
        return expected;
    }
    assert_eq!(expected.to_bits(), got.to_bits(), "function {slot}, input {x:?}");
    // Both functions return nonnegative finite magnitudes on the hull domain.
    let gap = expected.to_bits().abs_diff(platform.to_bits());
    ULP.with(|h| *h.borrow_mut()[slot].entry(gap).or_default() += 1);
    expected
}

pub fn sqrt(x: f64) -> f64 {
    compare(0, x, libm::sqrt(x), x.sqrt(), k::hu_sqrt(x).unwrap())
}

pub fn fabs(x: f64) -> f64 {
    compare(1, x, libm::fabs(x), x.abs(), k::hu_abs(x).unwrap())
}

pub fn report() {
    ULP.with(|h| {
        for (name, counts) in ["sqrt", "fabs"].iter().zip(h.borrow().iter()) {
            for (ulp, count) in counts {
                println!("// math {name} {ulp} {count}");
            }
        }
    });
}
