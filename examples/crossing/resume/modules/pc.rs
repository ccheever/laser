//! @ref LLP 0049.017.009.000#revised-experiment
#![allow(dead_code)]
use ibex_bc::{DecodeError, decode_inst};
use std::hint::black_box;
mod flat;
#[path = "decode.rs"]
mod k;
mod observe;
mod retry;
mod samples;
use k::Boundary;
mod walk;
use walk::*;

fn failure(pc: usize, written: usize, status: u8, wire: u8) -> Boundary {
    Boundary {
        pc: pc as _,
        written: written as _,
        count: 0,
        status,
        wire,
    }
}

fn done(pc: usize, n: usize) -> Boundary {
    Boundary {
        pc: pc as _,
        written: n as _,
        count: n as _,
        status: 0,
        wire: 0,
    }
}

// Independent typed decode, including error precedence at full capacity.
fn oracle(code: &[u8], out: &mut [u32]) -> Boundary {
    let (mut p, mut i) = (0, 0);
    while p < code.len() {
        let inst = match decode_inst(code, p) {
            Ok(x) => x,
            Err(DecodeError::UnknownOpcode { .. }) => return failure(p, i, 2, code[p]),
            Err(DecodeError::Truncated { .. }) => return failure(p, i, 3, code[p]),
            Err(e) => panic!("{e:?}"),
        };
        if i == out.len() {
            return failure(p, i, 4, code[p]);
        }
        out[i] = inst.pc as _;
        i += 1;
        p += inst.len as usize;
    }
    done(p, i)
}

#[inline(always)]
fn tuned(code: &[u8], out: &mut [u32]) -> Boundary {
    let (mut p, mut n) = (0, 0);
    while let Some(&wire) = code.get(p) {
        let len = WIDTH[wire as usize] as usize;
        if len == 0 {
            return failure(p, n, 2, wire);
        }
        if len > code.len() - p {
            return failure(p, n, 3, wire);
        }
        let Some(slot) = out.get_mut(n) else {
            return failure(p, n, 4, wire);
        };
        *slot = p as u32;
        n += 1;
        p += len;
    }
    done(p, n)
}

fn observe_count(b: Boundary, pcs: &[u32]) -> u64 {
    if b.status == 0 && b.count > 0 {
        pcs[b.count as usize - 1] as u64
    } else {
        ABSENT
    }
}

fn check(code: &[u8], cap: usize) {
    retry::check(code, cap);
    let mut want = vec![u32::MAX; cap + 1];
    let b = oracle(code, &mut want[..cap]);
    let expected = observe_count(b, &want[..cap]);
    for variant in 0..3 {
        let mut buf = vec![u32::MAX; cap + 1];
        let pcs = &mut buf[..cap];
        let r = match variant {
            0 => k::decode_pcs(code, pcs).unwrap(),
            1 => flat::boundaries::<true>(code, pcs),
            _ => tuned(code, pcs),
        };
        assert_eq!(r, b);
        assert_eq!(buf, want);
    }
    for init in [99, u32::MAX] {
        let mut buf = vec![init; cap + 1];
        assert_eq!(observe::last_pc(code, &mut buf[..cap]).unwrap(), expected);
        let n = b.written as usize;
        assert_eq!(buf[..n], want[..n]);
        assert!(buf[n..].iter().all(|v| *v == init));
    }
}

fn main() {
    retry::cases();
    for code in [&[][..], &[0x70, 2, 1], &[1, 255], &[1, 0x70], &[1, 1]] {
        for cap in 0..4 {
            check(code, cap)
        }
    }
    for (tail, status) in [(255, 2), (0x70, 3), (1, 4)] {
        let b = oracle(&[1, tail], &mut [0; 1]);
        assert_eq!((b.status, b.count, b.written), (status, 0, 1));
    }
    for byte in 0..=255 {
        for cap in 0..3 {
            check(&[1, byte], cap)
        }
    }
    for file in std::env::args().skip(1) {
        let data = std::fs::read(&file).unwrap();
        let module = ibex_bc::verify_module_header(&data).unwrap();
        let mut inputs = vec![];
        let mut rows = 0;
        for i in 0..module.header.num_functions {
            let code = module
                .function_code(&module.function_meta(i).unwrap())
                .unwrap();
            let typed = ibex_bc::decode_all(code).unwrap();
            let n = typed.len();
            for cap in [0, n / 2, n.saturating_sub(1), n, n + 1] {
                check(code, cap)
            }
            inputs.push((code, n));
            rows += n;
        }
        let name = std::path::Path::new(&file)
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap();
        eprintln!(
            "{name} {} functions {rows} instructions, typed size {}",
            inputs.len(),
            size_of::<ibex_bc::DecodedInst>()
        );
        for mode in ["full", "half"] {
            let mut batches: Vec<_> = inputs
                .iter()
                .map(|&(code, n)| (code, vec![77; if mode == "half" { n / 2 } else { n }]))
                .collect();
            retry::measure(
                &format!("{name}-{mode}-direct"),
                (3_000_000 / rows).max(1),
                &mut batches,
            );
            for op in ["decode", "observe"] {
                let obs = op == "observe";
                samples::paired(
                    &format!("{name}-{mode}-{op}"),
                    (3_000_000 / rows).max(1),
                    ["k", "k2", "matched", "tuned"],
                    |j| {
                        for (code, buf) in &mut batches {
                            let code = black_box(*code);
                            let pcs = black_box(buf.as_mut_slice());
                            if obs {
                                black_box(match j {
                                    0 | 1 => observe::last_pc(code, pcs).unwrap(),
                                    2 => observe_count(flat::boundaries::<true>(code, pcs), pcs),
                                    _ => observe_count(tuned(code, pcs), pcs),
                                });
                            } else {
                                black_box(match j {
                                    0 | 1 => k::decode_pcs(code, pcs).unwrap(),
                                    2 => flat::boundaries::<true>(code, pcs),
                                    _ => tuned(code, pcs),
                                });
                            }
                            black_box(pcs);
                        }
                    },
                );
            }
        }
        // Timed separately. Shipping Rust allocates and decodes operands.
        let mut times = vec![];
        for _ in 0..16 {
            let start = std::time::Instant::now();
            for _ in 0..64 {
                for &(code, _) in &inputs {
                    black_box(ibex_bc::decode_all(black_box(code)).unwrap());
                }
            }
            times.push(start.elapsed().as_nanos() / 64)
        }
        eprintln!("shipping ns {times:?}");
    }
}
