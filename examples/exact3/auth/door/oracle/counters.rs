// The normal suites cannot create 2^64 attempts. Exercise the installed
// translation functions directly, linked to the same K archive.
extern crate self as ad_bindings;
include!(concat!(env!("AD_ABI"), "/door.rs"));
include!("adapter/counters.inc");
use std::panic::{catch_unwind, AssertUnwindSafe};

fn observe(f: impl FnOnce() -> u64) -> Option<u64> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(n) => Some(n),
        Err(e) => {
            assert_eq!(
                e.downcast_ref::<&str>().copied(),
                Some("attempt to add with overflow")
            );
            None
        }
    }
}

fn main() {
    let mut compared = 0;
    for initial in [0, u64::MAX - 1, u64::MAX] {
        let expected = observe(|| initial + 1);
        let mut login = [initial, 0, 0, 0, 0];
        let got = observe(|| {
            let (active, wrapped) = start_attempt(&mut login);
            assert!(!active);
            assert!(ad_attempt(&mut login, 1, 5, 9, wrapped).unwrap());
            assert_eq!(login[1..], [1, 5, login[0], 9]);
            login[0]
        });
        assert_eq!(got, expected);
        if got.is_none() {
            assert_eq!(login, [initial, 0, 0, 0, 0]);
        }
        let mut flight = [initial, 0, 0, 0, 0, 0];
        let got = observe(|| issue_refresh(&mut flight, 1, 2, 3, 4));
        assert_eq!(got, expected);
        match got {
            Some(id) => assert_eq!(flight, [id, 1, 1, 2, 3, 4]),
            None => assert_eq!(flight, [initial, 0, 0, 0, 0, 0]),
        }
        let expected = if cfg!(debug_assertions) {
            expected
        } else {
            Some(initial)
        };
        let mut sweep = [0, 0, 1, initial];
        let got = observe(|| {
            assert_eq!(next_visit(&mut sweep), 3);
            sweep[3]
        });
        assert_eq!(got, expected);
        assert_eq!(
            sweep,
            [0, 0, u64::from(got.is_none()), expected.unwrap_or(initial)]
        );
        compared += 3;
    }
    println!("{compared}");
}
