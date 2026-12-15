use crate::{CodeError, PlanError, RegionKind};
include!("field_names.rs");

pub(super) fn span(bytes: &[u8], word: u64) -> &[u8] {
    let at = word as u32 as usize;
    &bytes[at..at + (word >> 32) as usize]
}

fn code_error(w: &[u64]) -> CodeError {
    use CodeError::*;
    let pc = w[6] as usize;
    let value = w[8] as u32;
    match w[5] {
        1 => Empty,
        2 => Truncated { pc },
        3 => UnknownOpcode {
            pc,
            byte: value as u8,
        },
        4 => NonFinite { pc },
        5 => BadIndex {
            pc,
            table: if w[7] == 60 {
                "strings"
            } else {
                table_id::name(w[7] as u8)
            },
            index: value,
        },
        6 => BadEnum {
            pc,
            name: "Stdlib",
            value: value as u8,
        },
        7 => NoReturn,
        8 => BadJump { pc, target: value },
        n => panic!("invalid K code error {n}"),
    }
}

pub(super) fn rejection(tag: u32, w: &[u64], data: &[u8]) -> PlanError {
    use PlanError::*;
    let table = match w[0] {
        4294967295 => "header",
        4294967294 => "directory",
        t => table_id::name(t as u8),
    };
    let row = w[1] as u32;
    let field = || field_name(table, w[2]).unwrap();
    let x = w[3];
    let y = w[4];
    match tag {
        1 => Truncated {
            needed: x as usize,
            available: y as usize,
        },
        2 => BadMagic,
        3 => DeriveOrder {
            row,
            dependency: x as u32,
        },
        4 => WrongEntry,
        5 => WrongSurface {
            plan: if x >> 32 == 0 {
                "gui".into()
            } else {
                std::str::from_utf8(span(data, x)).unwrap().into()
            },
            host: if y == 1 { "terminal" } else { "gui" },
        },
        6 => UnsupportedVersion(x as u32),
        7 => FormatDigestMismatch {
            expected: x,
            actual: y,
        },
        8 => UnadmittedTable { id: x as u8, table },
        9 => TableDigestMismatch {
            table,
            expected: x,
            actual: y,
        },
        10 => BadCount(x as u32),
        11 => BadUtf8,
        12 => TrailingBytes(x as usize),
        13 => UnknownEnum {
            table,
            field: field(),
            value: x as u8,
        },
        14 => BadReference {
            table,
            row,
            field: field(),
        },
        15 => BadCode {
            table,
            row,
            field: field(),
            error: code_error(w),
        },
        16 => UnknownValueTag(x as u8),
        17 => NonFiniteValue,
        18 => ValueTooDeep,
        19 => RegionArms {
            region: row,
            kind: RegionKind::from_wire(x as u8).unwrap(),
            arms: y as u32,
        },
        20 => ArmOwner { arm: row },
        21 => TimerWait { timer: row },
        22 => ZeroInterval { timer: row },
        23 => FrameTimer { timer: row },
        24 => MutationSlotOwned {
            mutation: row,
            slot: x as u32,
        },
        25 => MutationSlotType {
            mutation: row,
            slot: x as u32,
        },
        26 => FaceWeight {
            face: row,
            weight: x as u16,
        },
        27 => FaceStretch { face: row },
        28 => FaceSource { face: row },
        29 => DuplicateFace {
            family: row,
            face: x as u32,
            weight: y as u16,
            italic: w[2] != 0,
        },
        30 => StackMembers {
            stack: row,
            members: x as u32,
        },
        31 => StackMember { member: row },
        32 => GenericStacks,
        33 => TooManyStacks(x as usize),
        34 => SiteTooDeep { table, row },
        35 => TypeCycle { ty: row },
        _ => panic!("invalid K response {tag}"),
    }
}
