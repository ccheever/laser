//! Paired times with both implementations in one executable. Memory counters
//! are built into a second executable, never the timer.
#[cfg(not(feature = "placement"))]
use super::*;
#[cfg(not(feature = "placement"))]
use std::hint::black_box;

#[path = "pairs.rs"]
mod pairs;
pub(super) use pairs::pair;

#[cfg(not(feature = "placement"))]
fn walk(code: &[u8], decode: impl Fn(&[u8], usize) -> Result<DecodedInst, DecodeError>) {
    let mut pc = 0;
    while pc < code.len() {
        let inst = decode(code, pc).unwrap();
        pc += inst.len;
        black_box(inst);
    }
}

#[cfg(not(feature = "placement"))]
pub fn run(action: &str, name: &str, m: &ModuleView<'_>) {
    let parts = functions(m);
    let codes = parts.as_slice();
    pair(
        action,
        name,
        "walk",
        || {
            for &code in black_box(codes) {
                walk(code, ibex_bc::decode_inst);
            }
        },
        || {
            for &code in black_box(codes) {
                walk(code, decode::decode_inst);
            }
        },
    );
    pair(
        action,
        name,
        "collect",
        || {
            for &code in black_box(codes) {
                black_box(ibex_bc::decode_all(code).unwrap());
            }
        },
        || {
            for &code in black_box(codes) {
                black_box(collect_k(code).unwrap());
            }
        },
    );
    pair(
        action,
        name,
        "disasm",
        || {
            black_box(ibex_bc::disassemble_module(black_box(m)));
        },
        || {
            black_box(disasm::disassemble_module(black_box(m)));
        },
    );
    // Every unassigned lead and every single-byte truncation.
    // Keep the exact error and PC observable in both implementations.
    if name == "mini-react-runtime" {
        let bad = (0..=u8::MAX)
            .map(|b| [b])
            .filter(|b| ibex_bc::decode_inst(b, 0).is_err())
            .collect::<Vec<_>>();
        for b in &bad {
            assert_eq!(ibex_bc::decode_inst(b, 0), decode::decode_inst(b, 0));
        }
        pair(
            action,
            name,
            "errors",
            || {
                for code in black_box(&bad) {
                    black_box(ibex_bc::decode_inst(code, 0).unwrap_err());
                }
            },
            || {
                for code in black_box(&bad) {
                    black_box(decode::decode_inst(code, 0).unwrap_err());
                }
            },
        );
    }
    let capacity = parts.iter().map(|c| c.len()).max().unwrap();
    if action == "memory" {
        println!(
            "scratch {name} {} bytes per reusable buffer",
            capacity * size_of::<k::Instruction>()
        );
    }
    let mut left = vec![k::Instruction::default(); capacity];
    let mut right = left.clone();
    pair(
        action,
        name,
        "reuse",
        || {
            for &code in black_box(codes) {
                let mut pc = 0;
                let mut n = 0;
                while pc < code.len() {
                    let inst = ibex_bc::decode_inst(code, pc).unwrap();
                    left[n] = flatten(inst);
                    n += 1;
                    pc += inst.len;
                }
                black_box(&left[..n]);
            }
        },
        || {
            for &code in black_box(codes) {
                let b = k::decode_all(code, &mut right).unwrap();
                assert_eq!(b.status, 0);
                black_box(&right[..b.count as usize]);
            }
        },
    );
    for (case, inline) in [("table", true), ("separate", false)] {
        pair(
            action,
            name,
            case,
            || {
                for &code in black_box(codes) {
                    let b = if inline {
                        flat::all(code, &mut left)
                    } else {
                        flat::run::<false>(code, &mut left)
                    };
                    assert_eq!(b.status, 0);
                    black_box(&left[..b.count as usize]);
                }
            },
            || {
                for &code in black_box(codes) {
                    let b = k::decode_all(code, &mut right).unwrap();
                    assert_eq!(b.status, 0);
                    black_box(&right[..b.count as usize]);
                }
            },
        );
    }
    let exact = codes
        .iter()
        .map(|code| ibex_bc::decode_all(code).unwrap().len())
        .max()
        .unwrap();
    let mut l = vec![0u32; exact];
    let mut r = l.clone();
    if action == "memory" {
        println!(
            "index {name} max_bytes={capacity} max_rows={exact} exact_retained={} reserved_retained={} row_retained={}",
            r.capacity() * 4,
            capacity * 4,
            right.capacity() * size_of::<k::Instruction>()
        );
    }
    pair(
        action,
        name,
        "count",
        || {
            for &code in black_box(codes) {
                black_box(flat::boundaries::<false>(code, &mut []));
            }
        },
        || {
            for &code in black_box(codes) {
                black_box(k::count_insts(code).unwrap());
            }
        },
    );
    for (case, size) in [("pcs", false), ("sized", true)] {
        pair(
            action,
            name,
            case,
            || {
                for &code in black_box(codes) {
                    let cap = if size {
                        flat::boundaries::<false>(code, &mut []).count as usize
                    } else {
                        exact
                    };
                    let b = flat::boundaries::<true>(code, &mut l[..cap]);
                    assert_eq!(b.status, 0);
                    black_box(&l[..b.count as usize]);
                }
            },
            || {
                for &code in black_box(codes) {
                    let cap = if size {
                        k::count_insts(code).unwrap().count as usize
                    } else {
                        exact
                    };
                    let b = k::decode_pcs(code, &mut r[..cap]).unwrap();
                    assert_eq!(b.status, 0);
                    black_box(&r[..b.count as usize]);
                }
            },
        );
    }
    // Repeat the same typed Rust walker on both sides for timing noise.
    let control = || {
        for &code in black_box(codes) {
            walk(code, ibex_bc::decode_inst);
        }
    };
    pair(action, name, "control", control, control);
}
