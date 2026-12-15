// Compile the same public adapter bodies as the mixed Cargo packages.
// A second invocation substitutes stock union while preserving its answer.
#![allow(dead_code, unused_imports)]
include!(concat!(env!("ASH_ABI"), "/traced.rs"));
use exact_android_shell as stock;
use stock::{Input, PadButtonSample, PadAxisSample};
mod mixed {
    use crate as ash;
    use super::{Input, PadButtonSample, PadAxisSample};
    use std::sync::Arc;
    include!(concat!(env!("ASH_ABI"), "/public-view.rs"));
    include!(concat!(env!("ASH_ABI"), "/public-clock.rs"));
    include!("adapter/input.rs");

    pub fn time(seconds: u64, nanos: u64) -> u64 {
        stamp_ns(seconds, nanos)
    }
    pub fn max_words(pads: &PadReservations) -> usize {
        pads.root.iter().flatten()
            .flat_map(|dir| dir.iter().flatten())
            .flat_map(|dir| dir.iter().flatten())
            .map(|page| page.len()).max().unwrap_or(0)
    }
}
include!(concat!(env!("ASH_ABI"), "/stock-clock.rs"));

// Compile the same adapter against a binding that changes a completed
// call's result. A redundant K call followed by Rust maxima must fail.
mod changed {
    mod ash {
        pub use crate::{ash_derive, ash_extent};
        pub fn ash_union(a: u32, b: u32) -> Result<u32, crate::ffi::LaserError> {
            crate::ash_union(a, b).map(|word| !word)
        }
    }
    include!(concat!(env!("ASH_ABI"), "/public-view.rs"));
}

fn union(mode: &str) {
    for (a, b) in [
        ([0, 1, 7, u32::MAX], [1, 0, 7, 2]),
        ([3, 42, 1, 2], [1, 40, u32::MAX, 0]),
    ] {
        let expected = stock::Insets(a).union(stock::Insets(b)).0;
        match mode {
            "bypass" => assert_eq!(expected, stock::Insets(a).union(stock::Insets(b)).0),
            "public" => assert_eq!(expected, mixed::Insets(a).union(mixed::Insets(b)).0),
            "changed" => assert_eq!(
                expected.map(|word| !word),
                changed::Insets(a).union(changed::Insets(b)).0,
                "union discarded the changed K result"
            ),
            _ => unreachable!(),
        }
    }
}

fn clock_debug() {
    let samples = [
        (0, 5), (7, 2), (0, 0), (u64::MAX, u64::MAX),
        (0, u64::MAX), (u64::MAX, 0), (1, 0), (0, 1),
        (0, 1 << 63), (1 << 63, 0), (0, (1 << 63) + 1), ((1 << 63) + 1, 0),
    ];
    let expected = samples.map(|pair| stock::LaunchClock::start(|| pair));
    let actual = samples.map(|pair| mixed::LaunchClock::start(|| pair));
    assert_eq!(actual.map(|v| format!("{v:?}")), expected.map(|v| format!("{v:?}")));
    for (reference, clock) in expected.into_iter().zip(actual) {
        assert_eq!(format!("{clock:#?}"), format!("{reference:#?}"));
        assert_eq!(format!("{clock:x?}"), format!("{reference:x?}"));
        assert_eq!(format!("{clock:X?}"), format!("{reference:X?}"));
        for boot in [0, 5, u64::MAX] {
            assert_eq!(clock.wall_at(boot), reference.wall_at(boot));
        }
        for (a, b) in expected.into_iter().zip(actual) {
            assert_eq!(reference == a, clock == b);
        }
    }
}

fn clocks() {
    for (sec, ns) in [(2, 7), (18446744073, 709551615), (18446744073, 709551616),
                      (18446744074, 0), (18446744074, 999999999)] {
        let expected = std::panic::catch_unwind(|| stock_time(sec as i64, ns as i64));
        let actual = std::panic::catch_unwind(|| mixed::time(sec, ns));
        assert_eq!(expected.ok(), actual.ok(), "seconds={sec} nanos={ns}");
    }
}

fn button(device: i32, down: bool) -> Input {
    Input::PadButton(PadButtonSample {device, button:31, down, at_ns:0})
}
fn scale(n: i32) {
    let mut reference = stock::PadReservations::default();
    let mut pads = mixed::PadReservations::default();
    for device in (0..n).rev() {
        let event = button(device, true);
        assert_eq!(reference.admit(event, usize::MAX), pads.admit(event, usize::MAX));
        assert_eq!(reference.count(), pads.count());
    }
    assert!(reference.devices().eq(pads.devices()));
    assert!(mixed::max_words(&pads) <= 2 + 2 * 256);
    let snapshot = pads.clone();
    for device in (0..n).step_by(2) {
        assert_eq!(reference.remove(device), pads.remove(device));
    }
    assert_eq!(reference.count(), pads.count());
    assert!(reference.devices().eq(pads.devices()));
    assert!(snapshot.devices().eq(0..n));
    assert!(snapshot.count() == 2 * usize::try_from(n).unwrap());
}
fn boundaries() {
    let mut reference = stock::PadReservations::default();
    let mut pads = mixed::PadReservations::default();
    for device in [i32::MAX, 0, 255, 256, 65535, 65536, 16777215, 16777216, -1] {
        let event = button(device,true);
        assert_eq!(reference.admit(event, 3), pads.admit(event, 3));
        assert!(reference.devices().eq(pads.devices()));
    }
    let release = button(0,false);
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let a = catch_unwind(AssertUnwindSafe(||reference.admit(release,usize::MAX)));
    let b = catch_unwind(AssertUnwindSafe(||pads.admit(release,usize::MAX)));
    assert!(a.is_err() && b.is_err());
    assert_eq!(reference.count(), pads.count());
    assert_eq!(reference.admit(release,0),pads.admit(release,0));
    assert_eq!(reference.count(),pads.count());
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    union(&mode);
    if mode != "public" { return; }
    clock_debug();
    let hook=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    clocks();
    boundaries();
    std::panic::set_hook(hook);
    for n in [20000, 40000, 80000] {
        scale(n);
        println!("{n}");
    }
}
