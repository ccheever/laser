// The same binding and adapter as the Cargo overlay, compiled under
// independent overflow-checks and debug-assertions settings.
#![allow(unused_imports, dead_code)]
include!(concat!(env!("S"), "/abi/bake.rs"));
mod streaming { include!(concat!(env!("S"), "/stream/streaming.rs")); }
#[path = "adapter/coordinate_one.rs"]
mod adapter;
include!(concat!(env!("S"), "/profile_input.rs"));
mod coordinate;
use original::match_coordinate_type;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn observe(mut w: Vec<u32>, repair: impl FnOnce(&mut Vec<u32>)) -> (bool, Vec<u32>) {
    let failed = catch_unwind(AssertUnwindSafe(|| repair(&mut w))).is_err();
    (failed, w)
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut cases = coordinate::boundaries();
    let mut bad_suffix = cases[1].clone();
    bad_suffix.push(0);
    cases.extend([vec![], vec![0; 3], vec![0; 6], vec![0, 0, 0, 9, 0, 2 << 16], bad_suffix]);
    let overflow = observe(cases[3].clone(), original::match_coordinate_type).0;
    let mut passed = 0;
    let mut panics = 0;
    for input in cases {
        let expected = observe(input.clone(), original::match_coordinate_type);
        for repair in [adapter::match_coordinate_type as fn(&mut Vec<u32>),
                       |w| adapter::segmented(w, 3)] {
            let actual = observe(input.clone(), repair);
            if actual != expected {
                eprintln!("input {input:?} expected {expected:?} got {actual:?}");
                std::process::exit(1);
            }
            passed += 1;
            panics += usize::from(expected.0);
        }
    }
    println!("{} {overflow} {passed} {panics}", cfg!(debug_assertions));
}
