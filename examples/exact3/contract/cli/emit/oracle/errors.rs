use exact_plan::{CodeError, PlanError, RegionKind};
#[path = "adapter/errors.rs"]
mod errors;
fn main() {
    let cases = [
        PlanError::Truncated {
            needed: usize::MAX,
            available: usize::MAX,
        },
        PlanError::BadMagic,
        PlanError::DeriveOrder {
            row: u32::MAX,
            dependency: u32::MAX,
        },
        PlanError::WrongEntry,
        PlanError::WrongSurface {
            plan: "a\"\\\n界".into(),
            host: "a\"\\\n界",
        },
        PlanError::UnsupportedVersion(u32::MAX),
        PlanError::FormatDigestMismatch {
            expected: u64::MAX,
            actual: u64::MAX,
        },
        PlanError::UnadmittedTable {
            id: u8::MAX,
            table: "a\"\\\n界",
        },
        PlanError::TableDigestMismatch {
            table: "a\"\\\n界",
            expected: u64::MAX,
            actual: u64::MAX,
        },
        PlanError::BadCount(u32::MAX),
        PlanError::BadUtf8,
        PlanError::TrailingBytes(usize::MAX),
        PlanError::UnknownEnum {
            table: "a\"\\\n界",
            field: "a\"\\\n界",
            value: u8::MAX,
        },
        PlanError::BadReference {
            table: "a\"\\\n界",
            row: u32::MAX,
            field: "a\"\\\n界",
        },
        PlanError::BadCode {
            table: "a\"\\\n界",
            row: u32::MAX,
            field: "a\"\\\n界",
            error: CodeError::Empty,
        },
        PlanError::UnknownValueTag(u8::MAX),
        PlanError::NonFiniteValue,
        PlanError::ValueTooDeep,
        PlanError::RegionArms {
            region: u32::MAX,
            kind: RegionKind::Each,
            arms: u32::MAX,
        },
        PlanError::ArmOwner { arm: u32::MAX },
        PlanError::TimerWait { timer: u32::MAX },
        PlanError::ZeroInterval { timer: u32::MAX },
        PlanError::FrameTimer { timer: u32::MAX },
        PlanError::MutationSlotOwned {
            mutation: u32::MAX,
            slot: u32::MAX,
        },
        PlanError::MutationSlotType {
            mutation: u32::MAX,
            slot: u32::MAX,
        },
        PlanError::FaceWeight {
            face: u32::MAX,
            weight: u16::MAX,
        },
        PlanError::FaceStretch { face: u32::MAX },
        PlanError::FaceSource { face: u32::MAX },
        PlanError::DuplicateFace {
            family: u32::MAX,
            face: u32::MAX,
            weight: u16::MAX,
            italic: true,
        },
        PlanError::StackMembers {
            stack: u32::MAX,
            members: u32::MAX,
        },
        PlanError::StackMember { member: u32::MAX },
        PlanError::GenericStacks,
        PlanError::TooManyStacks(usize::MAX),
        PlanError::SiteTooDeep {
            table: "a\"\\\n界",
            row: u32::MAX,
        },
        PlanError::TypeCycle { ty: u32::MAX },
        PlanError::BadCode {
            table: "t",
            row: 42,
            field: "f",
            error: CodeError::Empty,
        },
        PlanError::BadCode {
            table: "t",
            row: 42,
            field: "f",
            error: CodeError::Truncated { pc: usize::MAX },
        },
        PlanError::BadCode {
            table: "t",
            row: 42,
            field: "f",
            error: CodeError::UnknownOpcode {
                pc: usize::MAX,
                byte: u8::MAX,
            },
        },
        PlanError::BadCode {
            table: "t",
            row: 42,
            field: "f",
            error: CodeError::NonFinite { pc: usize::MAX },
        },
        PlanError::BadCode {
            table: "t",
            row: 42,
            field: "f",
            error: CodeError::BadIndex {
                pc: usize::MAX,
                table: "a\"\\\n界",
                index: u32::MAX,
            },
        },
        PlanError::BadCode {
            table: "t",
            row: 42,
            field: "f",
            error: CodeError::BadEnum {
                pc: usize::MAX,
                name: "a\"\\\n界",
                value: u8::MAX,
            },
        },
        PlanError::BadCode {
            table: "t",
            row: 42,
            field: "f",
            error: CodeError::NoReturn,
        },
        PlanError::BadCode {
            table: "t",
            row: 42,
            field: "f",
            error: CodeError::BadJump {
                pc: usize::MAX,
                target: u32::MAX,
            },
        },
    ];
    for e in cases {
        let data = errors::project(&e);
        let want = format!("invalid plan: {e:?}");
        println!(
            "{}\t{}",
            data.iter().map(|b| format!("{b:02x}")).collect::<String>(),
            want
        );
    }
}
