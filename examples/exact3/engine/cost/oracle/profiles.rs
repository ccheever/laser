// Both versions get the same two process records and a 29 ns callback.
include!("abi/cost.rs");
use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};

thread_local! {
    static RECORDS: Cell<[(u64, u64); 2]> = const { Cell::new([(0,0); 2]) };
    static NEXT: Cell<usize> = const { Cell::new(0) };
}
mod libc {
    #[allow(non_camel_case_types)]
    pub struct rusage_info_v4 {
        pub ri_instructions: u64,
        pub ri_system_time: u64,
    }
    pub unsafe fn proc_pid_rusage(_: i32, version: i32, dst: *mut rusage_info_v4) -> i32 {
        assert_eq!(version, 4);
        let i = super::NEXT.get();
        super::NEXT.set(i + 1);
        let (ri_instructions, ri_system_time) = super::RECORDS.get()[i];
        dst.write(rusage_info_v4 {
            ri_instructions,
            ri_system_time,
        });
        0
    }
}
mod clock {
    pub use ::std::{mem, process};
    pub mod time {
        pub struct Instant;
        impl Instant {
            pub fn now() -> Self {
                Self
            }
            pub fn elapsed(&self) -> ::std::time::Duration {
                ::std::time::Duration::from_nanos(29)
            }
        }
    }
}
mod stock {
    use super::{clock as std, libc};
    include!("counter.inc");
}
mod port {
    use super::{clock as std, libc};
    include!("adapter-counter.inc");
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for readings in [
        [(2, 4), (1, 5)],
        [(1, 4), (2, 3)],
        [(2, 4), (1, 3)],
        [(2, 4), (2, 4)],
        [(1, 4), (2, 5)],
    ] {
        RECORDS.set(readings);
        let run = |k| {
            NEXT.set(0);
            let mut calls = 0;
            let result = catch_unwind(AssertUnwindSafe(|| {
                let callback = || {
                    calls += 1;
                    17
                };
                if k {
                    let (v, c, system) = port::marked(callback);
                    (v, c.instructions, c.ns, system)
                } else {
                    let (v, c, system) = stock::marked(callback);
                    (v, c.instructions, c.ns, system)
                }
            }))
            .map_err(|e| {
                let msg = e
                    .downcast_ref::<&str>()
                    .copied()
                    .or_else(|| e.downcast_ref::<String>().map(String::as_str));
                assert_eq!(msg, Some("attempt to subtract with overflow"));
                "overflow"
            });
            assert_eq!((calls, NEXT.get()), (1, 2));
            result
        };
        let expected = run(false);
        let actual = run(true);
        println!("{readings:?} rust={expected:?} k={actual:?}");
        assert_eq!(expected, actual, "{readings:?}");
    }
}
