use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;
use exact_game_core as exact_game_store;
include!("tracks.rs");
include!("fragile.rs");

fn report(deadline: Option<Tick>) {
    println!("{}", u64::from(deadline.is_some()));
    println!("{}", deadline.unwrap_or(Tick(0)).0);
}
fn main() {
    report(Still.until());
    let track = |start, ticks, bits| Track {
        value: 0.0, target: 1.0, start: Tick(start),
        phase: Phase::from_bits(bits), ticks, curve: Curve::Linear,
    };
    let values = [track(0, 0, 0), track(2, 3, 0), track(1, 9, 0),
        track(5, 0, 65535), track(u64::MAX, 0, 0), track(u64::MAX, 0, 1),
        track(u64::MAX - 1, 1, 1), track(0, u32::MAX, 1)];
    for alpha in values {
        for scale in values {
            report(Timed { alpha, scale }.until());
        }
    }
    std::panic::set_hook(Box::new(|_| {}));
    for n in 0..3 {
        let control = Rc::new(Control::default());
        control.until.set(n);
        let value = Fragile { value: 13, copy: 9, control };
        for _ in 0..3 {
            match catch_unwind(AssertUnwindSafe(|| value.until())) {
                Ok(end) => report(end),
                Err(panic) => {
                    let msg = panic.downcast_ref::<String>().map(String::as_str)
                        .or_else(|| panic.downcast_ref::<&str>().copied());
                    assert_eq!(msg, Some("until failure"));
                    println!("2\n0");
                }
            }
        }
    }
}
