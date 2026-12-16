//! Build the K lookup data using the engine's declared wire format.
//! Deliberately has no access to decode.rs or the compiler.
#![allow(dead_code)]
mod opcode;
mod spec;

use opcode::Opcode;
use spec::{OPCODE_SPECS, OpcodeSpec, OperandKind};

// Compact encodings are a property of the IBC version. Name them explicitly.
// The differential test checks this mapping against the actual typed decoder.
fn canonical(op: Opcode) -> Opcode {
    use Opcode::*;
    match op {
        LoadOne => LoadI8,
        LoadI16 => LoadI32,
        LoadStr8 | LoadStr16 => LoadStr,
        Jmp8 => Jmp,
        JTrue8 => JTrue,
        JFalse8 => JFalse,
        JLess8 => JLess,
        JLessN8 => JLessN,
        JLeN8 => JLeN,
        JStrictEq8 => JStrictEq,
        JStrictNeq8 => JStrictNeq,
        IncAndJLessN8 => IncAndJLessN,
        JStrictEqI8_8 => JStrictEqI8,
        JStrictNeqI8_8 => JStrictNeqI8,
        GetById8 => GetById,
        PutById8 => PutById,
        GetGlobalById8 => GetGlobalById,
        PutGlobalById8 => PutGlobalById,
        CallProp0_8 => CallProp0,
        CallProp1_8 => CallProp1,
        CallProp2_8 => CallProp2,
        NewObjectWithBuffer8 => NewObjectWithBuffer,
        NewArrayWithBuffer8 => NewArrayWithBuffer,
        NewArray8 => NewArray,
        NewClosure0 | NewClosure0_8 | NewClosure8 => NewClosure,
        NewClosure1_8 => NewClosure1,
        JTypeOf8 => JTypeOf,
        ThrowError8 => ThrowError,
        IterNext8 => IterNext,
        GetByIdx16 => GetByIdx,
        PutByIdx16 => PutByIdx,
        JNullish8 => JNullish,
        JNotNullish8 => JNotNullish,
        _ => op,
    }
}

fn layout(s: &OpcodeSpec) -> u8 {
    use OperandKind::*;
    let shape: String = s
        .operands
        .iter()
        .map(|field| match field.kind {
            I8 => 's',
            I16 => 'i',
            I32 | StrU32 => 'w',
            Rel8 => 'r',
            Rel16 => 'j',
            Rel32 => 'l',
            other => match other.byte_width() {
                1 => 'b',
                2 => 'h',
                _ => panic!("unhandled operand {other:?}"),
            },
        })
        .collect();
    match shape.as_str() {
        "b" if s.op == Opcode::LoadOne => 1,
        "bs" => 2,
        "bbs" => 3,
        "bi" => 4,
        "bh" | "bhb" | "bhbb" => 5,
        "bbh" | "bbhb" => 6,
        "bbbhb" => 7,
        "bbbbhb" => 8,
        "bw" => 9,
        "r" | "br" | "bbr" | "bbbr" => 10,
        "j" | "bj" | "bbj" | "bbbj" => 11,
        "l" => 12,
        "bsr" => 13,
        "bsj" => 14,
        "" | "b" | "bb" | "bbb" | "bbbb" | "bbbbb" | "bbbbbb" => 0,
        _ => panic!("unknown shape {} {shape}", s.name),
    }
}

fn main() {
    let mut table = [0u8; 512];
    for s in OPCODE_SPECS {
        let i = 2 * usize::from(s.byte);
        assert!((1..=8).contains(&s.byte_len));
        assert_eq!(table[i], 0);
        table[i] = (layout(s) << 4) | s.byte_len;
        table[i + 1] = canonical(s.op) as u8;
    }
    std::fs::write("layout.bin", table).unwrap();
}
