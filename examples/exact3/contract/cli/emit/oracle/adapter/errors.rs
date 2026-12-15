// The dependency supplies a tagged value, never preformatted diagnostic text.
use exact_plan::{CodeError, PlanError, RegionKind};

fn word(d: &mut Vec<u8>, v: u64) {
    d.extend(v.to_le_bytes());
}
fn text(d: &mut Vec<u8>, s: &str) {
    d.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    d.extend_from_slice(s.as_bytes());
}
fn plan_fields(d: &mut Vec<u8>, e: &PlanError) {
    match e {
        PlanError::Truncated { needed, available } => {
            d.push(1);
            word(d, *needed as u64);
            word(d, *available as u64);
        }
        PlanError::BadMagic => {
            d.push(2);
        }
        PlanError::DeriveOrder { row, dependency } => {
            d.push(3);
            word(d, *row as u64);
            word(d, *dependency as u64);
        }
        PlanError::WrongEntry => {
            d.push(4);
        }
        PlanError::WrongSurface { plan, host } => {
            d.push(5);
            text(d, plan);
            text(d, host);
        }
        PlanError::UnsupportedVersion(v) => {
            d.push(6);
            word(d, *v as u64);
        }
        PlanError::FormatDigestMismatch { expected, actual } => {
            d.push(7);
            word(d, *expected as u64);
            word(d, *actual as u64);
        }
        PlanError::UnadmittedTable { id, table } => {
            d.push(8);
            word(d, *id as u64);
            text(d, table);
        }
        PlanError::TableDigestMismatch {
            table,
            expected,
            actual,
        } => {
            d.push(9);
            text(d, table);
            word(d, *expected as u64);
            word(d, *actual as u64);
        }
        PlanError::BadCount(v) => {
            d.push(10);
            word(d, *v as u64);
        }
        PlanError::BadUtf8 => {
            d.push(11);
        }
        PlanError::TrailingBytes(v) => {
            d.push(12);
            word(d, *v as u64);
        }
        PlanError::UnknownEnum {
            table,
            field,
            value,
        } => {
            d.push(13);
            text(d, table);
            text(d, field);
            word(d, *value as u64);
        }
        PlanError::BadReference { table, row, field } => {
            d.push(14);
            text(d, table);
            word(d, *row as u64);
            text(d, field);
        }
        PlanError::BadCode {
            table,
            row,
            field,
            error,
        } => {
            d.push(15);
            text(d, table);
            word(d, *row as u64);
            text(d, field);
            code_fields(d, error);
        }
        PlanError::UnknownValueTag(v) => {
            d.push(16);
            word(d, *v as u64);
        }
        PlanError::NonFiniteValue => {
            d.push(17);
        }
        PlanError::ValueTooDeep => {
            d.push(18);
        }
        PlanError::RegionArms { region, kind, arms } => {
            d.push(19);
            word(d, *region as u64);
            word(
                d,
                match kind {
                    RegionKind::When => 0,
                    RegionKind::Each => 1,
                    RegionKind::Match => 2,
                },
            );
            word(d, *arms as u64);
        }
        PlanError::ArmOwner { arm } => {
            d.push(20);
            word(d, *arm as u64);
        }
        PlanError::TimerWait { timer } => {
            d.push(21);
            word(d, *timer as u64);
        }
        PlanError::ZeroInterval { timer } => {
            d.push(22);
            word(d, *timer as u64);
        }
        PlanError::FrameTimer { timer } => {
            d.push(23);
            word(d, *timer as u64);
        }
        PlanError::MutationSlotOwned { mutation, slot } => {
            d.push(24);
            word(d, *mutation as u64);
            word(d, *slot as u64);
        }
        PlanError::MutationSlotType { mutation, slot } => {
            d.push(25);
            word(d, *mutation as u64);
            word(d, *slot as u64);
        }
        PlanError::FaceWeight { face, weight } => {
            d.push(26);
            word(d, *face as u64);
            word(d, *weight as u64);
        }
        PlanError::FaceStretch { face } => {
            d.push(27);
            word(d, *face as u64);
        }
        PlanError::FaceSource { face } => {
            d.push(28);
            word(d, *face as u64);
        }
        PlanError::DuplicateFace {
            family,
            face,
            weight,
            italic,
        } => {
            d.push(29);
            word(d, *family as u64);
            word(d, *face as u64);
            word(d, *weight as u64);
            word(d, *italic as u64);
        }
        PlanError::StackMembers { stack, members } => {
            d.push(30);
            word(d, *stack as u64);
            word(d, *members as u64);
        }
        PlanError::StackMember { member } => {
            d.push(31);
            word(d, *member as u64);
        }
        PlanError::GenericStacks => {
            d.push(32);
        }
        PlanError::TooManyStacks(v) => {
            d.push(33);
            word(d, *v as u64);
        }
        PlanError::SiteTooDeep { table, row } => {
            d.push(34);
            text(d, table);
            word(d, *row as u64);
        }
        PlanError::TypeCycle { ty } => {
            d.push(35);
            word(d, *ty as u64);
        }
    }
}
fn code_fields(d: &mut Vec<u8>, e: &CodeError) {
    match e {
        CodeError::Empty => {
            d.push(1);
        }
        CodeError::Truncated { pc } => {
            d.push(2);
            word(d, *pc as u64);
        }
        CodeError::UnknownOpcode { pc, byte } => {
            d.push(3);
            word(d, *pc as u64);
            word(d, *byte as u64);
        }
        CodeError::NonFinite { pc } => {
            d.push(4);
            word(d, *pc as u64);
        }
        CodeError::BadIndex { pc, table, index } => {
            d.push(5);
            word(d, *pc as u64);
            text(d, table);
            word(d, *index as u64);
        }
        CodeError::BadEnum { pc, name, value } => {
            d.push(6);
            word(d, *pc as u64);
            text(d, name);
            word(d, *value as u64);
        }
        CodeError::NoReturn => {
            d.push(7);
        }
        CodeError::BadJump { pc, target } => {
            d.push(8);
            word(d, *pc as u64);
            word(d, *target as u64);
        }
    }
}
pub fn project(e: &PlanError) -> Vec<u8> {
    let mut d = Vec::new();
    plan_fields(&mut d, e);
    d
}
