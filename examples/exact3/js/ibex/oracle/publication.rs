// Compiled only in the supplemental overlay after the two unchanged suites.
// The controls act on the returned native values, never on the Rust assertions.
use super::*;
use crate::k::challenge::{self, Fault::*};

fn write(w: &mut ReplyWriter, wide: bool, raw: &[u8]) -> Result<(), ReplyDecodeErr> {
    if wide {
        w.write_utf16(raw)
    } else {
        w.write_latin1(raw)
    }
}

// The audit's seed. Run both bindings, ignore what they say and publish stock Rust.
fn discard(w: &mut ReplyWriter, wide: bool, raw: &[u8]) -> Result<(), ReplyDecodeErr> {
    let _ = crate::k::ibx_reservation(raw, wide, 63).unwrap();
    let _ = crate::k::ibx_string(raw, wide, &mut [0; 63], 0, 63).unwrap();
    if wide {
        w.stock_utf16(raw)
    } else {
        w.stock_latin1(raw)
    }
}

#[test]
fn harvest_publication() {
    let mut probes = 0;
    let mut discarded = 0;
    let mut traps = 0;
    for wide in [false, true] {
        let raw: &[u8] = if wide { &[233, 0] } else { &[233] };
        let expected = [3, 2, 2, 0, 0, 0, 195, 169];
        for fault in [Normal, ReserveZero, Tag, Length, WriteZero] {
            for seeded in [false, true] {
                let mut w = ReplyWriter::new(64);
                w.out.push(3);
                challenge::begin(fault);
                let answer = if seeded {
                    discard(&mut w, wide, raw)
                } else {
                    write(&mut w, wide, raw)
                };
                let calls = challenge::end();
                let refused = matches!(
                    answer,
                    Err(ReplyDecodeErr::Fault(RuntimeFault::MemoryLimitExceeded {
                        limit_bytes: 64
                    }))
                );
                let observed = match fault {
                    Normal => answer.is_ok() && w.out == expected,
                    ReserveZero | WriteZero => refused && w.out == [3],
                    Tag => answer.is_ok() && w.out == [3, 9, 2, 0, 0, 0, 195, 169],
                    Length => answer.is_ok() && w.out == expected[..7],
                    _ => unreachable!(),
                };
                assert_eq!(
                    calls,
                    if !seeded && fault == ReserveZero {
                        1
                    } else {
                        3
                    }
                );
                if seeded && fault != Normal {
                    assert!(answer.is_ok() && w.out == expected);
                    assert!(
                        !observed,
                        "accepted discarded K result {fault:?} wide={wide}"
                    );
                    discarded += 1;
                } else {
                    assert!(
                        observed,
                        "unpublished K result {fault:?} wide={wide} {:?}",
                        w.out
                    );
                    probes += 1;
                }
            }
        }
        for fault in [ReserveTrap, WriteTrap] {
            let mut w = ReplyWriter::new(64);
            w.out.push(3);
            challenge::begin(fault);
            let result =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| write(&mut w, wide, raw)));
            let calls = challenge::end();
            let err = result.expect_err("adapter hid a native trap");
            let msg = err.downcast_ref::<String>().unwrap();
            assert!(msg.contains(if fault == ReserveTrap {
                "OverflowTrap"
            } else {
                "BoundsTrap"
            }));
            assert_eq!(calls, if fault == ReserveTrap { 1 } else { 3 });
            assert_eq!(w.out, [3]);
            traps += 1;
        }
    }
    println!("IBX_PUBLICATION {probes} {discarded} {traps}");
}
