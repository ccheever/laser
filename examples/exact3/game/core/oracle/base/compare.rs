use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;
include!("fixture.rs");

fn compare(kind: u32, a: u64, b: u64) -> u32 {
    let compared = |v: u64| Compared(v as u32, v >> 32 != 0);
    let allocation = |v: u64| Allocated {
        allocation: Rc::new(()),
        trace: Rc::default(),
        copy: v as usize,
    };
    let fragile = |v: u64| Fragile {
        value: v as u32,
        copy: (v >> 32) as u32,
        control: Rc::default(),
    };
    let answer = catch_unwind(AssertUnwindSafe(|| match kind {
        0 => a == b,
        1 => f32::from_bits(a as u32) == f32::from_bits(b as u32),
        2 => compared(a) == compared(b),
        3 => allocation(a) == allocation(b),
        4 => fragile(a) == fragile(b),
        5 => Touchy(a as u32) == Touchy(b as u32),
        _ => unreachable!(),
    }));
    match answer {
        Ok(same) => u32::from(same),
        Err(panic) => {
            let text = panic.downcast_ref::<&str>().unwrap();
            assert_eq!(*text, if kind == 2 { "comparison failure" } else { "a comparison panics" });
            2
        }
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for kind in 0..6 {
        let cases: &[u64] = match kind {
            1 => &[0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc00000, 1, 0xffffffff],
            2 => &[0, 1, 2, 1<<32, (1<<32)+1, (1<<32)+2, (2<<32)-1],
            5 => &[0, 1, 2, 0xffffffff],
            _ => &[0, 1, 2, 1<<32, u64::MAX],
        };
        for &a in cases {
            for &b in cases {
                for armed in [false, true] {
                    PANIC_ON_COMPARE.set(armed);
                    let first = compare(kind, a, b);
                    let latch = u32::from(PANIC_ON_COMPARE.get());
                    let retry = compare(kind, a, b);
                    println!("{kind} {a} {b} {} {}", u32::from(armed), first + 4 * latch + 8 * retry);
                }
            }
        }
    }
}
