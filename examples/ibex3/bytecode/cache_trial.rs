//! @ref LLP 0045.001#experiment — same bytes, distinct access patterns.
#![allow(dead_code)]
use ibex_bc::{
    DecodeError, DecodedInst, DecodedOp, Opcode, OperandKind, decode::distinct_inline_caches,
};
use std::{env, fs, hint::black_box, path::Path};

#[path = "called/decode.rs"]
mod called;
#[path = "graph/decode.rs"]
mod decoder;
#[path = "direct/decode.rs"]
mod direct;
mod flat;
#[path = "graph/cache_use.rs"]
mod graph;
#[path = "lean/decode.rs"]
mod lean;
include!("bridge.rs");
#[path = "named/decode.rs"]
mod k;
mod pairs;
#[path = "placed/decode.rs"]
mod placed;
#[path = "replay/decode.rs"]
mod replay;
#[path = "wrong/decode.rs"]
mod wrong;

use k::CacheUse;
const _: () = assert!(usize::BITS == 64);

fn success(code: &[u8], distinct: bool) -> CacheUse {
    CacheUse {
        pc: code.len().try_into().unwrap(),
        distinct,
        ..Default::default()
    }
}

fn failure(err: DecodeError) -> CacheUse {
    let (pc, status, wire) = match err {
        DecodeError::EndOfStream { pc } => (pc, 1, 0),
        DecodeError::UnknownOpcode { pc, byte } => (pc, 2, byte),
        DecodeError::Truncated { pc, op } => (pc, 3, op as u8),
    };
    CacheUse {
        pc: pc.try_into().unwrap(),
        status,
        wire,
        distinct: false,
    }
}

fn shipping(code: &[u8]) -> CacheUse {
    match ibex_bc::decode_all(code) {
        Ok(rows) => success(code, distinct_inline_caches(code, &rows)),
        Err(e) => failure(e),
    }
}

fn typed(code: &[u8]) -> CacheUse {
    let mut pc = 0;
    let mut seen = [false; 256];
    let mut distinct = true;
    while pc < code.len() {
        let inst = match ibex_bc::decode_inst(code, pc) {
            Ok(inst) => inst,
            Err(e) => return failure(e),
        };
        if distinct {
            for operand in ibex_bc::spec::spec_for_op(inst.opcode).operands {
                if operand.kind == OperandKind::IcU8 {
                    let index = code[pc + usize::from(operand.byte_offset)];
                    distinct &= !std::mem::replace(&mut seen[usize::from(index)], true);
                }
            }
        }
        pc += inst.len;
    }
    success(code, distinct)
}

fn has_cache(op: u8) -> bool {
    matches!(op, 0x42..=0x45 | 0x5e | 0x64 | 0x65)
}

#[inline(always)]
fn matched<const FFI: bool>(code: &[u8]) -> CacheUse {
    let mut seen = [false; 256];
    let mut distinct = true;
    let mut pc = 0;
    while pc < code.len() {
        macro_rules! fields {
            ($r:expr) => {{
                let row = $r;
                (row.status, row.wire, row.width, row.op)
            }};
        }
        let (status, wire, width, op) = if FFI {
            fields!(placed::decode_inst(code, pc as u64).unwrap())
        } else {
            fields!(flat::read(code, pc))
        };
        if status != 0 {
            return CacheUse {
                pc: pc as u32,
                status,
                wire,
                distinct: false,
            };
        }
        let n = width as usize;
        assert!(n != 0 && n <= code.len() - pc);
        pc += n;
        if distinct && has_cache(op) {
            distinct = !std::mem::replace(&mut seen[usize::from(code[pc - 1])], true);
        }
    }
    success(code, distinct)
}

macro_rules! consume {
    ($variant:ident, $bytes:expr) => {{
        let r = $variant::cache_use($bytes).unwrap();
        CacheUse {
            pc: r.pc,
            status: r.status,
            wire: r.wire,
            distinct: r.distinct,
        }
    }};
}

fn direct_rust(code: &[u8]) -> CacheUse {
    let table = include_bytes!("layout.bin");
    let mut pc = 0;
    let mut seen = [false; 256];
    let mut distinct = true;
    while pc < code.len() {
        let wire = code[pc];
        let i = usize::from(wire) * 2;
        let width = usize::from(table[i] & 15);
        if width == 0 || width > code.len() - pc {
            return CacheUse {
                pc: pc as u32,
                status: if width == 0 { 2 } else { 3 },
                wire,
                distinct: false,
            };
        }
        pc += width;
        if distinct && has_cache(table[i + 1]) {
            distinct = !std::mem::replace(&mut seen[usize::from(code[pc - 1])], true);
        }
    }
    success(code, distinct)
}

fn full_rows(code: &[u8], expected: &[DecodedInst]) {
    macro_rules! verify {
        ($module:ident) => {{
            let mut rows = vec![$module::Instruction::default(); expected.len()];
            let batch = $module::decode_all(code, &mut rows).unwrap();
            assert_eq!(
                (batch.pc as usize, batch.status, batch.count as usize),
                (code.len(), 0, expected.len())
            );
            for (&r, &inst) in rows.iter().zip(expected) {
                assert_eq!($module::decode_inst(code, inst.pc as u64).unwrap(), r);
                let want = flatten(inst);
                assert_eq!(
                    (
                        r.pc, r.target, r.a, r.b, r.c, r.d, r.e, r.f, r.status, r.width, r.wire,
                        r.op
                    ),
                    (
                        want.pc,
                        want.target,
                        want.a,
                        want.b,
                        want.c,
                        want.d,
                        want.e,
                        want.f,
                        want.status,
                        want.width,
                        want.wire,
                        want.op
                    )
                );
            }
        }};
    }
    verify!(k);
    verify!(decoder);
    verify!(lean);
    verify!(called);
    verify!(placed);
    verify!(replay);
    #[cfg(feature = "selection")]
    {
        verify!(same);
        verify!(allsame);
        verify!(selected);
        verify!(allwords);
    }
    #[cfg(feature = "choices")]
    {
        use choices::*;
        let mut control = vec![k::Instruction::default(); expected.len()];
        let batch = flat::all(code, &mut control);
        assert_eq!(
            (batch.pc as usize, batch.status, batch.count as usize),
            (code.len(), 0, expected.len())
        );
        for (&row, &inst) in control.iter().zip(expected) {
            assert_eq!(row, flatten(inst));
        }
        verify!(same);
        verify!(selected);
        verify!(sourcebits);
        verify!(retained);
        verify!(split);
        verify!(late);
        verify!(port);
        verify!(width);
        verify!(rest);
        verify!(both);
        verify!(earlyport);
        verify!(earlywidth);
        verify!(earlyrest);
        verify!(earlyboth);
    }
}

#[cfg(feature = "choices")]
mod choices;
#[cfg(feature = "imports")]
mod imports;
#[cfg(feature = "selection")]
mod selection;
#[cfg(feature = "selection")]
use selection::{allsame, allwords, same, selected};

fn check(code: &[u8]) {
    let want = shipping(code);
    #[cfg(feature = "imports")]
    imports::verify(code, want);
    #[cfg(feature = "selection")]
    selection::verify(code, want);
    #[cfg(feature = "choices")]
    choices::verify(code, want);
    for result in [
        typed(code),
        direct_rust(code),
        consume!(direct, code),
        consume!(lean, code),
        matched::<false>(code),
        matched::<true>(code),
        consume!(graph, code),
        consume!(k, code),
        consume!(called, code),
        consume!(placed, code),
        consume!(replay, code),
    ] {
        assert_eq!(result, want, "{code:02x?}");
    }
}

fn validate() {
    check(&[]);
    let mut forms = 0;
    let mut ops = std::collections::BTreeSet::new();
    for wire in 0..=255u8 {
        let Some(op) = ibex_bc::Opcode::from_u8(wire) else {
            check(&[wire]);
            continue;
        };
        let spec = ibex_bc::spec::spec_for_op(op);
        let n = usize::from(spec.byte_len);
        let mut bytes = vec![0; n];
        bytes[0] = wire;
        for end in 1..=n {
            check(&bytes[..end]);
        }
        check(&bytes.repeat(2));
        let row = flat::read(&bytes, 0);
        let mut operands = spec.operands.iter().filter(|o| o.kind == OperandKind::IcU8);
        let cache = operands.next();
        assert_eq!(has_cache(row.op), cache.is_some());
        if let Some(operand) = cache {
            forms += 1;
            ops.insert(format!("0x{:02x}", row.op));
            assert_eq!(usize::from(operand.byte_offset) + 1, n);
            assert!(operands.next().is_none());
            for index in 0..=255u8 {
                bytes[n - 1] = index;
                let mut test = bytes.clone();
                test.extend([0x81, 0, 0, index]);
                check(&test);
                *test.last_mut().unwrap() = !index;
                check(&test);
            }
        }
    }
    assert_eq!(forms, 14);
    let derived = ops.into_iter().collect::<Vec<_>>().join(",");
    assert!(include_str!("cache_use.lsrk").contains(&format!("r.op in ({derived})")));
    let mut all: Vec<_> = (0..=255u8).flat_map(|i| [0x81, 0, 0, i]).collect();
    check(&all);
    assert!(shipping(&all).distinct);
    all.extend([0x81, 0, 0, 255]);
    check(&all);
    assert!(!shipping(&all).distinct);
    for (wire, status) in [(0xff, 2), (0x09, 3)] {
        all.push(wire);
        assert_eq!(shipping(&all).status, status);
        check(&all);
        all.pop();
    }
    println!("checked every wire, {forms} cache forms, all indices and error precedence");
}

fn mismatch() {
    let bytes = [0u8, 0, 9, 0, 0, 0, 0, 0];
    assert!(wrong::cache_use(&bytes[..2]).unwrap().distinct);
    let input = wrong::LaserSlice {
        ptr: bytes.as_ptr(),
        len: 8,
    };
    let sentinel = wrong::CacheUse {
        pc: 99,
        status: 7,
        ..Default::default()
    };
    let batch = wrong::Batch {
        count: 99,
        ..Default::default()
    };
    let slot = wrong::Instruction {
        pc: 99,
        ..Default::default()
    };
    let mut slots = [slot; 2];
    let out = wrong::LaserMutSlice {
        ptr: slots.as_mut_ptr(),
        len: 2,
    };
    let (mut result, mut count) = (sentinel, batch);
    // Disjoint initialized storage, exact lengths, all live across both calls.
    unsafe {
        assert_eq!(wrong::wrong_cache_use(input, &mut result), 4);
        assert_eq!(wrong::wrong_decode_all(input, out, &mut count), 4);
    }
    assert_eq!((result, count), (sentinel, batch));
    assert_eq!(slots, [wrong::decode_inst(&bytes, 0).unwrap(), slot]);
    println!("caught unused shape fault on row two, preserved public outputs and first row");
}

fn run(action: &str, name: &str, codes: &[&[u8]]) {
    let ready: Vec<_> = codes
        .iter()
        .map(|code| ibex_bc::decode_all(code).unwrap())
        .collect();
    if action == "check" {
        for (code, rows) in codes.iter().zip(&ready) {
            full_rows(code, rows);
            check(code);
        }
        let unique = codes.iter().filter(|code| shipping(code).distinct).count();
        let rows = ready.iter().map(Vec::len).sum::<usize>();
        let retained =
            ready.iter().map(Vec::capacity).sum::<usize>() * size_of::<ibex_bc::DecodedInst>();
        println!(
            "{name} {} functions {rows} rows {unique} unique {retained} ready payload bytes",
            codes.len()
        );
        return;
    }
    #[cfg(feature = "imports")]
    imports::measure(action, name, codes, &ready);
    #[cfg(feature = "selection")]
    selection::measure(action, name, codes, &ready);
    #[cfg(feature = "choices")]
    choices::measure(action, name, codes, &ready);
    #[cfg(not(any(feature = "imports", feature = "selection", feature = "choices")))]
    baseline(action, name, codes, &ready);
}

fn baseline(action: &str, name: &str, codes: &[&[u8]], ready: &[Vec<DecodedInst>]) {
    macro_rules! walk {
        ($f:expr) => {
            || {
                for &code in black_box(codes) {
                    black_box($f(black_box(code)));
                }
            }
        };
    }
    let imported = walk!(|c| consume!(graph, c));
    let named = walk!(|c| consume!(k, c));
    let exact = walk!(|c| consume!(placed, c));
    let certified = walk!(|c| consume!(lean, c));
    let narrow = walk!(|c| consume!(direct, c));
    pairs::pair(
        action,
        name,
        "matched-lean",
        walk!(matched::<false>),
        certified,
    );
    pairs::pair(
        action,
        name,
        "specialized-direct",
        walk!(direct_rust),
        narrow,
    );
    pairs::pair(action, name, "lean-direct", certified, narrow);
    pairs::pair(action, name, "shipping-graph", walk!(shipping), imported);
    pairs::pair(action, name, "typed-graph", walk!(typed), imported);
    pairs::pair(
        action,
        name,
        "matched-graph",
        walk!(matched::<false>),
        imported,
    );
    pairs::pair(
        action,
        name,
        "matched-named",
        walk!(matched::<false>),
        named,
    );
    pairs::pair(
        action,
        name,
        "matched-placed",
        walk!(matched::<false>),
        exact,
    );
    pairs::pair(action, name, "graph-named", imported, named);
    pairs::pair(action, name, "named-placed", named, exact);
    pairs::pair(
        action,
        name,
        "called-placed",
        walk!(|c| consume!(called, c)),
        exact,
    );
    pairs::pair(action, name, "ffi-placed", walk!(matched::<true>), exact);
    pairs::pair(
        action,
        name,
        "placed-replay",
        exact,
        walk!(|c| consume!(replay, c)),
    );
    // Separate context. The left side already owns rows used for other work.
    pairs::pair(
        action,
        name,
        "ready-graph",
        || {
            for (&code, rows) in black_box(codes).iter().zip(black_box(ready)) {
                black_box(distinct_inline_caches(black_box(code), black_box(rows)));
            }
        },
        imported,
    );
}

fn main() {
    let action = env::args().nth(1).unwrap();
    if action == "check" {
        validate();
        mismatch();
    }
    let mut stream: Vec<_> = (0..=255u8).flat_map(|i| [0x81, 0, 0, i]).collect();
    for (name, offset) in [("early-repeat", 7), ("late-repeat", 1023)] {
        let saved = stream[offset];
        stream[offset] = 0;
        assert!(!shipping(&stream).distinct);
        run(&action, name, &[&stream]);
        stream[offset] = saved;
    }
    for file in env::args().skip(2) {
        let data = fs::read(&file).unwrap();
        let module = ibex_bc::verify_module_header(&data).unwrap();
        let name = Path::new(&file).file_stem().unwrap().to_str().unwrap();
        let codes: Vec<_> = (0..module.header.num_functions)
            .map(|i| {
                module
                    .function_code(&module.function_meta(i).unwrap())
                    .unwrap()
            })
            .collect();
        run(&action, name, &codes);
    }
}
