//! @ref LLP 0046.016#decision-test — same process, independent typed
//! decoder for correctness, inlineable Rust table walk for timing.
#![allow(dead_code)]
use super::{flat, k, measure};
use std::hint::black_box;

#[path = "called/decode.rs"]
mod called;
#[path = "helper/decode.rs"]
mod helper;
#[path = "placed/decode.rs"]
mod placed;
#[path = "replay/decode.rs"]
mod replay;

// Preserve the safe Rust signature. Also exercise one non-inlined call
// per function. This matches granularity, but Rust still owns its ABI.
macro_rules! rust_control {
    ($name:ident, $hint:ident) => {
        mod $name {
            use super::{flat, k};
            #[inline($hint)]
            pub fn count_insts(code: &[u8]) -> Result<k::Boundary, ()> {
                Ok(flat::boundaries::<false>(code, &mut []))
            }

            #[inline($hint)]
            pub fn decode_pcs(code: &[u8], dst: &mut [u32]) -> Result<k::Boundary, ()> {
                Ok(flat::boundaries::<true>(code, dst))
            }
        }
    };
}
rust_control!(integrated, always);
rust_control!(separate, never);

pub fn check(code: &[u8], cap: usize, count: k::Boundary, want: k::Boundary, pcs: &[u32]) {
    macro_rules! verify {
        ($m:ident) => {{
            let probe = $m::count_insts(code).unwrap();
            let mut scratch = vec![u32::MAX; cap + 1];
            let filled = $m::decode_pcs(code, &mut scratch[..cap]).unwrap();
            for (got, target) in [(probe, count), (filled, want)] {
                assert_eq!(got.pc, target.pc);
                assert_eq!(got.count, target.count);
                assert_eq!(got.written, target.written);
                assert_eq!(got.status, target.status);
                assert_eq!(got.wire, target.wire);
            }
            assert_eq!(scratch, pcs);
        }};
    }
    verify!(integrated);
    verify!(separate);
    verify!(helper);
    verify!(called);
    verify!(placed);
    verify!(replay);
}

pub fn run(action: &str, name: &str, codes: &[&[u8]]) {
    let cap = codes
        .iter()
        .map(|c| ibex_bc::decode_all(c).unwrap().len())
        .max()
        .unwrap();
    let mut l = vec![0u32; cap];
    let mut r = vec![0u32; cap];
    if action == "memory" {
        println!(
            "index {name} max_rows={cap} retained_bytes={}",
            r.capacity() * 4
        );
    }
    macro_rules! compare {
        ($base:ident, $trial:ident, $case:literal) => {
            measure::pair(
                action,
                name,
                concat!($case, "-count"),
                || {
                    for &code in black_box(codes) {
                        black_box($base::count_insts(code).unwrap());
                    }
                },
                || {
                    for &code in black_box(codes) {
                        black_box($trial::count_insts(code).unwrap());
                    }
                },
            );
            measure::pair(
                action,
                name,
                concat!($case, "-pcs"),
                || {
                    for &code in black_box(codes) {
                        let b = $base::decode_pcs(code, &mut l).unwrap();
                        assert_eq!(b.status, 0);
                        black_box(b);
                        black_box(&l[..b.count as usize]);
                    }
                },
                || {
                    for &code in black_box(codes) {
                        let b = $trial::decode_pcs(code, &mut r).unwrap();
                        assert_eq!(b.status, 0);
                        black_box(b);
                        black_box(&r[..b.count as usize]);
                    }
                },
            );
        };
    }

    compare!(integrated, k, "k");
    compare!(integrated, helper, "helper");
    compare!(integrated, called, "called");
    compare!(integrated, placed, "placed");
    compare!(integrated, replay, "replay");
    compare!(separate, k, "separate-vs-k");
    compare!(separate, placed, "separate-vs-placed");
    if action != "memory" {
        compare!(k, placed, "k-vs-placed");
        compare!(helper, placed, "helper-vs-placed");
        compare!(called, placed, "called-vs-placed");
    }
}
