mod tables {
    include!("adapter/tables.rs");
}
extern crate alloc;
use exact_core_plan::{
    clipboard_identity, direct, vocab, DISPLAY_TOGGLE, GUARD_CALLS, OPTIONAL_DISPLAY, PAGINATED,
};
use exact_plan::{Opcode, Operand};
mod support {
    include!(concat!(env!("OUT_DIR"), "/guards.rs"));
}
mod theme {
    include!(concat!(env!("OUT_DIR"), "/token.rs"));
}
mod code {
    include!(concat!(env!("RUST_TREE"), "/engine/core-plan/src/code.rs"));
}

fn dump(tag: &str, body: &[u8], result: &[u64]) {
    print!("{tag} ");
    for x in body {
        print!("{x:02x}");
    }
    for x in result {
        print!(" {x}");
    }
    println!();
}

fn scan(body: &[u8]) {
    use code::{ExpressionError::*, Value::*};
    let mut dst = vec![];
    let mut s = code::Scan::default();
    s.walk(body, |i| {
        dst.extend([
            i.op as u64,
            i.operand,
            i.second,
            i.third,
            i.string.map_or(u32::MAX, |id| id.0) as u64,
            i.function.map_or(u32::MAX, |f| f as u32) as u64,
        ])
    });
    let n = s.instructions;
    let (rc, tag, value) = match s.literal(body) {
        Ok(Bool(b)) => (0, 0, b as u64),
        Ok(Number(v)) => (0, 1, v.to_bits()),
        Ok(Str(id)) => (0, 2, id.0 as u64),
        Err(Shape) => (1, 0, 0),
        Err(Opcode(op)) => (2, op as u64, 0),
    };
    assert_eq!(s.instructions, 2 * n);
    dst.extend([rc, n as u64, tag, value]);
    dump("scan", body, &dst);
}
#[cfg(not(bench))]
include!("plans.rs");
#[cfg(bench)]
include!("bench.rs");
#[cfg(all(not(bench), not(generated)))]
fn main() {
    plans();
    for body in [
        &[][..],
        &[40],
        &[1, 0, 40],
        &[1, 1, 40],
        &[1, 255, 40],
        &[2, 0, 0, 0, 0],
        &[2, 0, 0, 0, 0, 40],
        &[2, 0, 0, 0, 0, 40, 40],
        &[3, 2, 0, 0, 0, 0, 40],
        &[3, 4, 40],
        &[1, 1, 40, 40],
    ] {
        scan(body);
    }
    let mut seed = 0x5eed_u32;
    for id in 0..=255 {
        let Some(op) = Opcode::from_wire(id) else {
            continue;
        };
        let mut bytes = vec![id];
        for field in op.operands() {
            let width = match field {
                Operand::U8 | Operand::Enum(_) => 1,
                Operand::U16 => 2,
                Operand::F64 => 8,
                _ => 4,
            };
            for _ in 0..width {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                bytes.push((seed >> 24) as u8);
            }
        }
        if op == Opcode::Call {
            bytes[1] = 62;
        }
        bytes.push(Opcode::Return as u8);
        scan(&bytes);
    }
    for bits in [0u64, 1, 1 << 63, 0x7ff8000055550001, u64::MAX] {
        scan(&[&[0][..], &bits.to_le_bytes(), &[40]].concat());
    }
}
#[cfg(bench)]
fn main() {
    benchmark();
}
