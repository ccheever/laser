//! @ref LLP 0045#instruction-contract — native 64-bit differential driver.
use ibex_bc::{DecodeError, DecodedInst, DecodedOp, ModuleView, Opcode, spec};
use std::{env, fs, mem::size_of, path::Path};

mod disasm;
mod flat;
mod format;
#[path = "decode.rs"]
mod k;
mod measure;
#[cfg(feature = "placement")]
mod placement;
include!("bridge.rs");

const _: () = assert!(usize::BITS == 64);

fn error(status: u8, pc: usize, byte: u8) -> DecodeError {
    match status {
        1 => DecodeError::EndOfStream { pc },
        2 => DecodeError::UnknownOpcode { pc, byte },
        3 => DecodeError::Truncated {
            pc,
            op: Opcode::from_u8(byte).unwrap(),
        },
        _ => panic!("unexpected K status {status}"),
    }
}

// The upstream disassembler imports this exact interface.
mod decode {
    use super::*;
    pub use ibex_bc::DecodeError;

    pub fn decode_inst(code: &[u8], pc: usize) -> Result<DecodedInst, DecodeError> {
        let r = k::decode_inst(code, pc as u64).unwrap();
        match r.status {
            0 => Ok(expand(r)),
            s => Err(error(s, r.pc as usize, r.wire)),
        }
    }
}

// A one-byte instruction is possible at every offset. Allocate private
// scratch before decoding and expose only fully committed typed output.
fn collect_k(code: &[u8]) -> Result<Vec<DecodedInst>, DecodeError> {
    let mut rows = vec![k::Instruction::default(); code.len()];
    let b = k::decode_all(code, &mut rows).unwrap();
    if b.status != 0 {
        return Err(error(b.status, b.pc as usize, b.wire));
    }
    rows.truncate(b.count as usize);
    Ok(rows.into_iter().map(expand).collect())
}

fn checked_batch(code: &[u8], rows: &mut [k::Instruction]) -> k::Batch {
    let mut peer = rows.to_vec();
    let mut separate = peer.clone();
    let expected = flat::all(code, &mut peer);
    assert_eq!(flat::run::<false>(code, &mut separate), expected);
    assert_eq!(separate, peer);
    let got = k::decode_all(code, rows).unwrap();
    assert_eq!(expected, got);
    assert_eq!(peer, rows);
    got
}

fn check_one(code: &[u8], pc: usize) {
    let want = ibex_bc::decode_inst(code, pc);
    let got = k::decode_inst(code, pc as u64).unwrap();
    let expected = match want {
        Ok(inst) => flatten(inst),
        Err(e) => {
            let (status, wire) = match e {
                DecodeError::EndOfStream { .. } => (1, 0),
                DecodeError::UnknownOpcode { byte, .. } => (2, byte),
                DecodeError::Truncated { op, .. } => (3, op as u8),
            };
            k::Instruction {
                pc: pc as u64,
                wire,
                status,
                ..Default::default()
            }
        }
    };
    assert_eq!(got, expected, "pc={pc} code={code:02x?}");
    assert_eq!(decode::decode_inst(code, pc), want);
}

fn check_boundaries(code: &[u8], batch: k::Batch, prefix: &[DecodedInst]) {
    let batch = k::Boundary {
        pc: batch.pc,
        count: batch.count,
        written: 0,
        status: batch.status,
        wire: batch.wire,
    };
    assert_eq!(k::count_insts(code).unwrap(), batch);
    assert_eq!(flat::boundaries::<false>(code, &mut []), batch);
    let n = prefix.len();
    for cap in [0, n / 2, n.saturating_sub(1), n, n + 1] {
        let mut pcs = vec![u32::MAX; cap + 1];
        let mut control = pcs.clone();
        let got = k::decode_pcs(code, &mut pcs[..cap]).unwrap();
        let want = if cap < n {
            k::Boundary {
                written: cap as u32,
                pc: prefix[cap].pc as u32,
                count: 0,
                status: 4,
                wire: prefix[cap].opcode as u8,
            }
        } else {
            k::Boundary {
                written: n as u32,
                ..batch
            }
        };
        assert_eq!(got, want);
        assert_eq!(flat::boundaries::<true>(code, &mut control[..cap]), want);
        for (i, &pc) in pcs.iter().enumerate() {
            assert_eq!(
                pc,
                if i < cap.min(n) {
                    prefix[i].pc as u32
                } else {
                    u32::MAX
                }
            );
        }
        assert_eq!(control, pcs);
        #[cfg(feature = "placement")]
        placement::check(code, cap, batch, want, &pcs);
    }
}

fn check_batch(code: &[u8]) {
    let want = ibex_bc::decode_all(code);
    assert_eq!(collect_k(code), want, "code={code:02x?}");
    let marker = k::Instruction {
        pc: u64::MAX,
        ..Default::default()
    };
    let mut scratch = vec![marker; code.len() + 1];
    let b = checked_batch(code, &mut scratch);
    match want {
        Ok(insts) => {
            check_boundaries(code, b, &insts);
            let n = insts.len();
            assert_eq!(
                (b.pc as usize, b.count as usize, b.status, b.wire),
                (code.len(), n, 0, 0)
            );
            for (actual, inst) in scratch.iter().zip(&insts) {
                assert_eq!(*actual, flatten(*inst));
            }
            assert!(scratch[n..].iter().all(|v| *v == marker));
            for cap in [0, n / 2, n.saturating_sub(1), n] {
                scratch.fill(marker);
                let v = checked_batch(code, &mut scratch[..cap]);
                assert!(scratch[cap..].iter().all(|v| *v == marker));
                if cap < n {
                    assert_eq!(
                        (v.pc as usize, v.wire, v.count, v.status),
                        (insts[cap].pc, insts[cap].opcode as u8, 0, 4)
                    );
                } else {
                    assert_eq!(v, b);
                }
            }
        }
        Err(e) => {
            assert_eq!(b.count, 0);
            assert_eq!(error(b.status, b.pc as usize, b.wire), e);
            let prefix = ibex_bc::decode_all(&code[..b.pc as usize]).unwrap();
            check_boundaries(code, b, &prefix);
            assert!(scratch[prefix.len()..].iter().all(|v| *v == marker));
            assert_eq!(checked_batch(code, &mut scratch[..prefix.len()]), b);
            // A failed operation cannot poison the next successful call.
            let retry = k::decode_all(&[1], &mut scratch).unwrap();
            assert_eq!((retry.count, retry.status), (1, 0));
            assert_eq!(scratch[0], flatten(ibex_bc::decode_inst(&[1], 0).unwrap()));
        }
    }
}

fn exercise() {
    check_batch(&[]);
    for pc in [0, 1, 1usize << 32, usize::MAX] {
        check_one(&[], pc);
        check_one(&[1], pc);
    }
    let mut seed = 51u32;
    let mut cuts = 0;
    let mut valid = 0;
    for wire in 0..=255u8 {
        let mut b = [1u8; 10];
        b[2] = wire;
        for trial in 0..80 {
            for (i, byte) in b[3..].iter_mut().enumerate() {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                *byte = match trial {
                    0 => 0,
                    1 => 255,
                    2 => 128,
                    3 => 127,
                    4..=10 => {
                        if i == trial - 4 {
                            128
                        } else {
                            0
                        }
                    }
                    11..=17 => {
                        if i == trial - 11 {
                            127
                        } else {
                            255
                        }
                    }
                    _ => (seed >> 24) as u8,
                };
            }
            check_one(&b, 2);
            check_one(&b[2..], 0);
            if trial == 0 {
                let n = Opcode::from_u8(wire).map_or(1, |op| {
                    valid += 1;
                    op.byte_len()
                });
                for end in 3..2 + n {
                    cuts += 1;
                    check_one(&b[..end], 2);
                    check_batch(&b[..end]);
                }
                check_batch(&b[..2 + n]);
            }
        }
    }
    assert_eq!(valid, ibex_bc::OPCODE_SPECS.len());
    println!("256 wires, {valid} assigned, {cuts} interior cuts, 80 payloads per wire at two PCs");
}

fn functions<'a>(module: &ModuleView<'a>) -> Vec<&'a [u8]> {
    (0..module.header.num_functions)
        .map(|i| {
            module
                .function_code(&module.function_meta(i).unwrap())
                .unwrap()
        })
        .collect()
}

fn check_app(module: &ModuleView<'_>) {
    let functions = functions(module);
    let mut instructions = 0;
    let mut bytes = 0;
    for code in &functions {
        check_batch(code);
        for inst in ibex_bc::decode_all(code).unwrap() {
            instructions += 1;
            check_one(code, inst.pc);
            for end in inst.pc + 1..inst.pc + inst.len {
                check_one(&code[..end], inst.pc);
            }
        }
        bytes += code.len();
        check_one(code, code.len());
    }
    // Keep the valid prefix and exact diagnostic text through the real caller.
    let mut bytes_for_error = module.bytes.to_vec();
    let first = module.function_meta(0).unwrap();
    let start = (module.header.code_off + first.code_off) as usize;
    let end = start + first.code_len as usize;
    assert!(end > start + 1);
    bytes_for_error[start..end].fill(1);
    for (wire, message) in [(255, "<invalid 0xff>"), (9, "<truncated>")] {
        bytes_for_error[end - 1] = wire;
        let broken = ModuleView {
            bytes: &bytes_for_error,
            header: module.header,
        };
        let want = ibex_bc::disassemble_module(&broken);
        assert!(want.contains(message));
        assert_eq!(disasm::disassemble_module(&broken), want);
    }
    let text = ibex_bc::disassemble_module(module);
    assert_eq!(disasm::disassemble_module(module), text);
    println!(
        "{} functions {bytes} bytes {instructions} instructions {} disassembly bytes",
        functions.len(),
        text.len()
    );
}

fn main() {
    let action = env::args().nth(1).unwrap();
    if action == "check" {
        println!(
            "row bytes K={} Rust={}",
            size_of::<k::Instruction>(),
            size_of::<DecodedInst>()
        );
        exercise();
    }
    for file in env::args().skip(2) {
        let data = fs::read(&file).unwrap();
        let module = ibex_bc::verify_module_header(&data).unwrap();
        let name = Path::new(&file).file_stem().unwrap().to_str().unwrap();
        if action == "check" {
            print!("{name} ");
            check_app(&module);
        } else {
            #[cfg(feature = "placement")]
            placement::run(&action, name, &functions(&module));
            #[cfg(not(feature = "placement"))]
            measure::run(&action, name, &module);
        }
    }
}
