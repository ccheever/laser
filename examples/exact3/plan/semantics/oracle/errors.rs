fn error_cases() -> Vec<PlanError> {
    use PlanError::*;
    let mut cases = vec![
        Truncated {
            needed: usize::MAX,
            available: 0,
        },
        BadMagic,
        DeriveOrder {
            row: 123,
            dependency: 456,
        },
        WrongEntry,
        WrongSurface {
            plan: "火💡\0\n\r\t\\\"e\u{301}".repeat(6),
            host: "terminal",
        },
        UnsupportedVersion(u32::MAX),
        FormatDigestMismatch {
            expected: u64::MAX,
            actual: 9007199254740993,
        },
        UnadmittedTable {
            id: 59,
            table: "extra",
        },
        TableDigestMismatch {
            table: "views",
            expected: 42,
            actual: 41,
        },
        BadCount(114),
        BadUtf8,
        TrailingBytes(usize::MAX),
        UnknownEnum {
            table: "views",
            field: "key",
            value: 255,
        },
        BadReference {
            table: "x\"",
            row: 8,
            field: "y\n",
        },
        UnknownValueTag(6),
        NonFiniteValue,
        ValueTooDeep,
        ArmOwner { arm: 13 },
        TimerWait { timer: 39 },
        ZeroInterval { timer: 10 },
        FrameTimer { timer: 1 },
        MutationSlotOwned {
            mutation: 4,
            slot: 5,
        },
        MutationSlotType {
            mutation: 2,
            slot: 3,
        },
        FaceWeight {
            face: 7,
            weight: u16::MAX,
        },
        FaceStretch { face: 9 },
        FaceSource { face: 2 },
        StackMembers {
            stack: 0,
            members: 65,
        },
        StackMember { member: 1 },
        GenericStacks,
        TooManyStacks(usize::MAX),
        SiteTooDeep {
            table: "regions",
            row: 9,
        },
        TypeCycle { ty: 0 },
    ];
    for kind in [RegionKind::When, RegionKind::Match, RegionKind::Each] {
        cases.push(RegionArms {
            region: 5,
            kind,
            arms: 17,
        });
    }
    for italic in [true, false] {
        cases.push(DuplicateFace {
            family: 1,
            face: 2,
            weight: 300,
            italic,
        });
    }
    for error in [
        CodeError::Empty,
        CodeError::Truncated { pc: usize::MAX },
        CodeError::UnknownOpcode { pc: 42, byte: 255 },
        CodeError::NonFinite { pc: 1 },
        CodeError::BadIndex {
            pc: 17,
            table: "a\\b",
            index: u32::MAX,
        },
        CodeError::BadEnum {
            pc: 0,
            name: "field",
            value: 202,
        },
        CodeError::NoReturn,
        CodeError::BadJump { pc: 55, target: 10 },
    ] {
        cases.push(error.at("slots", 123, "init"));
    }
    cases
}
