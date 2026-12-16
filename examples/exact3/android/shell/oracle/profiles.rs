// The workspace checks overflow even in release. Exercise each compiler
// setting independently so the adapter also works for standalone builds.
#![allow(dead_code, unused_imports)]
use std::panic::{catch_unwind, AssertUnwindSafe};
mod ash {
    include!(concat!(env!("ASH_ABI"), "/shell.rs"));
}
mod original {
    include!(concat!(env!("RUST_TREE"), "/android/shell/src/input.rs"));
}
include!(concat!(env!("ASH_ABI"), "/stock-clock.rs"));
mod mixed {
    use crate::{
        ash,
        original::{Input, PadAxisSample, PadButtonSample},
    };
    use std::sync::Arc;
    include!("adapter/input.rs");
    include!(concat!(env!("ASH_ABI"), "/stamp.rs"));
    pub fn time(sec: u64, ns: u64) -> u64 {
        stamp_ns(sec, ns)
    }
}

fn result<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|p| match p.downcast_ref::<&str>() {
        Some(text) => text.to_string(),
        None => p.downcast_ref::<String>().unwrap().clone(),
    })
}
fn main() {
    std::panic::set_hook(Box::new(|info| {
        if info.payload().is::<String>() {
            eprintln!("{info}");
        }
    }));
    for (s, n) in [
        (18446744073, 709551615),
        (18446744073, 709551616),
        (18446744074, 0),
        (u64::MAX, u64::MAX),
        (1, u64::MAX),
        (0, 0),
    ] {
        assert_eq!(
            result(|| stock_time(s as i64, n as i64)),
            result(|| mixed::time(s, n)),
            "timestamp {s} {n}"
        );
    }
    let mut a = original::PadReservations::default();
    let mut b = mixed::PadReservations::default();
    for (down, spare) in [
        (true, 3),
        (false, usize::MAX),
        (false, 0),
        (true, 1),
        (false, 1),
    ] {
        let event = original::Input::PadButton(original::PadButtonSample {
            device: 7,
            button: 31,
            down,
            at_ns: 3,
        });
        assert_eq!(
            result(|| a.admit(event, spare)),
            result(|| b.admit(event, spare)),
            "release down={down} spare={spare}"
        );
        assert_eq!(a.count(), b.count());
        assert!(a.devices().eq(b.devices()));
    }
    assert_eq!(a.remove(7), b.remove(7));
    assert_eq!(a.count(), b.count());
    println!(
        "checked={} debug={}",
        result(|| stock_time(18446744074, 0)).is_err(),
        cfg!(debug_assertions)
    );
}
