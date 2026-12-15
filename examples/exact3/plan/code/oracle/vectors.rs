mod graph;
mod pages;
use exact_plan::{bytecode::*, Opcode, Stdlib};
use std::fs::write;

pub fn main() {
    vector_cases();
    convenience();
    graph::cases();
    pages::cases();
    // Includes the entire stdlib_tables_and_transitive_walk_agree roster.
    let mut rows = Vec::new();
    for b in 0..=255u8 {
        if let Some(f) = Stdlib::from_wire(b) {
            rows.push(
                stdlib_list_stepped(f) as u8
                    | ((stdlib_checks_string_extent(f) as u8) << 1)
                    | ((stdlib_returns_option(f) as u8) << 2),
            );
        }
    }
    write("flags.bin", rows).unwrap();
    let mut ops = Vec::new();
    for b in 0..=255u8 {
        if let Some(op) = Opcode::from_wire(b) {
            let text = js_binary_operator(op).unwrap_or("").as_bytes();
            ops.extend_from_slice(text);
            ops.resize(ops.len() + 2 - text.len(), 0);
        }
    }
    write("ops.bin", ops).unwrap();
}

use exact_plan::{
    asm::{Arg, Asm},
    bytes::Reader,
    Code, CodeError, Operand,
};
#[allow(unused_imports)]
mod fixtures {
    include!(env!("PLAN_FIXTURES"));
    pub fn plan() -> Plan {
        sample()
    }
}
fn words(dst: &mut Vec<u8>, data: &[u32]) {
    for n in data {
        dst.extend(n.to_le_bytes());
    }
}

fn error(result: Result<(), CodeError>) -> [u32; 4] {
    use CodeError::*;
    match result {
        Ok(()) => [0; 4],
        Err(Empty) => [1, 0, 0, 0],
        Err(Truncated { pc }) => [2, pc as _, 0, 0],
        Err(UnknownOpcode { pc, byte }) => [3, pc as _, 0, byte as _],
        Err(NonFinite { pc }) => [4, pc as _, 0, 0],
        Err(BadIndex { pc, table, index }) => [
            5,
            pc as _,
            match table {
                "types" => 0,
                "slots" => 6,
                "derives" => 7,
                "resources" => 8,
                "mutations" => 9,
                "resource_pages" => 59,
                "strings" => 60,
                _ => panic!("{table}"),
            },
            index,
        ],
        Err(BadEnum {
            pc,
            name: "Stdlib",
            value,
        }) => [
            6,
            pc as _,
            env!("STDLIB_INDEX").parse().unwrap(),
            value as _,
        ],
        Err(NoReturn) => [7, 0, 0, 0],
        Err(BadJump { pc, target }) => [8, pc as _, 0, target],
        v => panic!("{v:?}"),
    }
}
fn vector_cases() {
    let mut p = fixtures::plan();
    let mut cases = vec![
        vec![],
        vec![4],
        vec![250, 40],
        vec![6, 7, 0, 0, 0, 40],
        vec![6, 1, 0, 0, 0, 40],
        vec![33, 63, 40],
        vec![33, 62, 40],
        vec![29, 0, 0, 0, 0, 40],
        // The first jump records offset 5 as a boundary. The second
        // must still be strictly forward, including at that boundary.
        vec![29, 10, 0, 0, 0, 29, 4, 0, 0, 0, 40],
        vec![29, 10, 0, 0, 0, 29, 5, 0, 0, 0, 40],
        vec![29, 10, 0, 0, 0, 29, 6, 0, 0, 0, 40],
        vec![29, 10, 0, 0, 0, 29, 10, 0, 0, 0, 40],
        vec![29, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 240, 63, 40],
        vec![29, 5, 0, 0, 0, 40],
        vec![4, 48, 12, 0, 0, 0, 4, 29, 12, 0, 0, 0, 40],
        vec![4, 48, 12, 0, 0, 0, 4, 29, 13, 0, 0, 0, 40, 40],
        vec![29, 11, 0, 0, 0, 4, 49, 12, 0, 0, 0, 4, 40],
        vec![29, 12, 0, 0, 0, 4, 49, 12, 0, 0, 0, 4, 40],
        vec![4, 48, 13, 0, 0, 0, 4, 48, 14, 0, 0, 0, 4, 4, 40],
        vec![41, 255, 0, 0, 0],
        vec![0, 0, 0, 0, 0, 0, 0, 240, 127, 40],
        vec![33, 255, 40],
        vec![54, 0, 0, 0, 0, 40],
    ];
    let mut forward = Asm::new();
    let l = forward.label();
    let e = forward.label();
    forward
        .bool(false)
        .jump_if_false(l)
        .number(1.0)
        .jump(e)
        .place(l)
        .number(2.0)
        .place(e);
    write("forward.bin", forward.finish()).unwrap();
    let mut seed = 0x1c220975u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let mut emit = vec![];
    for op in Opcode::ALL {
        let mut args = vec![];
        let mut row = vec![op as u8, op.operands().len().try_into().unwrap()];
        for &o in op.operands() {
            let x = next();
            let (kind, bits, arg) = match o {
                Operand::U8 => (1, x as u8 as u64, Arg::U8(x as _)),
                Operand::U16 => (2, x as u16 as u64, Arg::U16(x as _)),
                Operand::U32 => (3, x as u64, Arg::U32(x)),
                Operand::F64 => (4, 1f64.to_bits(), Arg::F64(1.0)),
                Operand::Str => (5, x as u64, Arg::Str(exact_plan::StrId(x))),
                Operand::Enum(_) => (6, x as u8 as u64, Arg::Enum(x as _)),
                Operand::Idx(_) => (7, x as u64, Arg::Idx(x)),
            };
            args.push(arg);
            row.push(kind);
            row.extend(bits.to_le_bytes());
        }
        let mut a = Asm::new();
        a.op(op, &args);
        let bytes = a.finish();
        row.push(bytes.len().try_into().unwrap());
        row.extend(&bytes);
        emit.extend(row);
        for end in 1..=bytes.len() {
            cases.push(bytes[..end].to_vec());
        }
    }
    write("emit.bin", emit).unwrap();
    cases.push(p.code.to_vec());
    for _ in 0..160 {
        let n = next() % 20;
        let mut v: Vec<_> = (0..n).map(|_| (next() >> 24) as u8).collect();
        if !v.is_empty() {
            v[0] = (next() % 61) as u8;
        }
        cases.push(v);
    }
    let mut lengths = [0u32; 61];
    lengths[0] = p.types.len().try_into().unwrap();
    lengths[6] = p.slots.len().try_into().unwrap();
    lengths[7] = p.derives.len().try_into().unwrap();
    lengths[8] = p.resources.len().try_into().unwrap();
    lengths[9] = p.mutations.len().try_into().unwrap();
    lengths[60] = p.strings.len().try_into().unwrap();
    let mut checks = vec![];
    words(&mut checks, &lengths);
    let mut steps = vec![];
    for body in cases {
        let mut r = Reader::new(&body);
        loop {
            let at = r.position();
            let d = decode(&mut r);
            words(
                &mut steps,
                &[
                    body.len().try_into().unwrap(),
                    at as _,
                    r.position().try_into().unwrap(),
                ],
            );
            steps.extend(&body);
            match d {
                Ok(ins) => {
                    steps.push(ins.op as u8);
                    for x in ins.args {
                        steps.extend(x.to_le_bytes());
                    }
                    steps.extend(ins.number.to_bits().to_le_bytes());
                }
                Err(e) => {
                    assert_eq!(e.pc, at);
                    steps.push(255);
                    break;
                }
            }
            if r.is_empty() {
                break;
            }
        }
        p.code = body.into();
        let len = p.code.len().try_into().unwrap();
        words(&mut checks, &[len, 0, len]);
        checks.extend(p.code.as_ref());
        words(&mut checks, &error(p.check_code(Code { offset: 0, len })));
    }
    p.code = vec![4, 40, 40].into();
    for (offset, len) in [(u32::MAX, 1), (3, 1), (4, 0), (1, 2)] {
        words(&mut checks, &[3, offset, len]);
        checks.extend(p.code.as_ref());
        words(&mut checks, &error(p.check_code(Code { offset, len })));
    }
    write("steps.bin", steps).unwrap();
    write("checks.bin", checks).unwrap();
}

fn convenience() {
    use exact_plan::{DerivesId, MutationsId, ResourcesId, SlotsId, StrId, TypesId};
    let mut a = Asm::new();
    let target = a.label();
    a.number(f64::from_bits(0xfff8000000000042))
        .bool(true)
        .str(StrId(7))
        .load_slot(SlotsId(8))
        .load_derive(DerivesId(9))
        .load_resource(ResourcesId(10))
        .load_param(65535)
        .load_item(2)
        .load_index(3)
        .load_bound(4)
        .field(5)
        .record(TypesId(11))
        .list(u32::MAX)
        .native_props(2)
        .call(Stdlib::Join)
        .store_slot(SlotsId(12))
        .command(StrId(13), 300)
        .send(MutationsId(14), StrId(15), 400)
        .refresh(ResourcesId(16))
        .pending_resource(ResourcesId(17))
        .pending_mutation(MutationsId(18))
        .failed_mutation(MutationsId(19))
        .failure_mutation(MutationsId(20))
        .failed_resource(ResourcesId(21))
        .failure_resource(ResourcesId(22))
        .current_resource(ResourcesId(23))
        .bind_local()
        .load_local(6)
        .drop_local()
        .jump_if_none(target)
        .each_item(Opcode::Map, target)
        .each_item(Opcode::Filter, target)
        .place(target)
        .simple(Opcode::Unit)
        .place(target);
    write("sugar.bin", a.finish()).unwrap();
}

#[cfg(test)]
pub fn refusals() {
    use exact_plan::{ArmsId, ResourcesId};
    use std::panic::{catch_unwind, AssertUnwindSafe};
    fn refuses(f: impl FnOnce()) {
        assert!(catch_unwind(AssertUnwindSafe(f)).is_err());
    }
    let mut a = Asm::new();
    let l = a.label();
    assert!(!a.is_placed(l));
    a.place(l);
    assert!(a.is_placed(l));
    refuses(|| {
        Asm::new().is_placed(l);
    });
    refuses(|| {
        Asm::new().place(l);
    });
    refuses(|| {
        Asm::new().simple(Opcode::Number);
    });
    refuses(|| {
        Asm::new().op(Opcode::Number, &[Arg::U8(1)]);
    });
    refuses(|| {
        Asm::new().op(Opcode::Send, &[Arg::U8(0); 4]);
    });
    refuses(|| {
        a.each_item(Opcode::Jump, l);
    });
    let mut pending = Asm::new();
    pending.jump(l);
    assert_eq!(pending.position(), 5);
    refuses(|| {
        pending.finish();
    });
    let mut resolved = Asm::new();
    resolved.jump(l);
    let own = resolved.label();
    resolved.place(own);
    assert_eq!(resolved.finish(), [29, 5, 0, 0, 0, 40]);

    let mut p = fixtures::plan();
    let last = Some(ArmsId(u32::MAX));
    assert_eq!(p.frame_cut(last, last), Some(0));
    refuses(|| {
        p.frame_cut(last, None);
    });
    refuses(|| {
        p.owner_frames(&[0], last, |_| None);
    });
    let bad = Some(ArmsId(10000));
    assert_eq!(p.frame_cut(None, bad), None);
    assert_eq!(p.frame_cut(bad, bad), Some(0));
    refuses(|| {
        p.frame_cut(bad, None);
    });
    refuses(|| {
        p.owner_frames(&[0], bad, |_| None);
    });
    assert_eq!(
        p.owner_frames(&[1, 2], None, |_| unreachable!()),
        Some(&[][..])
    );
    let invalid = Code {
        offset: u32::MAX,
        len: 1,
    };
    refuses(|| {
        let _ = page_query_key(&p, ResourcesId(12345), invalid);
    });
    let alias = [7, 0, 0, 0, 0, 40];
    p.derives[0].body = invalid;
    p.derives[0].owner = None;
    p.derives[0].unsettled = false;
    refuses(|| {
        page_derive(&p, 0);
    });
    p.derives[0].unsettled = true;
    assert!(page_derive(&p, 0).is_none());
    assert!(p.unsettled_body(0).is_some());
    refuses(|| {
        p.read_code(&alias);
    });
    refuses(|| {
        p.read_code_in(&alias, &[0], |_| None);
    });
    refuses(|| {
        is_literal(&p, &alias);
    });
    refuses(|| {
        let _ = transitive_instructions(&p, &alias).count();
    });
    p.derives[0].owner = Some(ArmsId(0));
    assert!(p.read_code_in(&alias, &[0], |_| None).is_none());
    p.derives[0].owner = bad;
    refuses(|| {
        p.read_code_in(&alias, &[0], |_| None);
    });
    assert!(instructions(&[255, 4]).count() == 1);
}
