// Lossless Rust enum projections for the lead's PlanError and PlanCodeError.
fn code_words(error: &CodeError) -> (u32, usize, &'static str, u32) {
    use CodeError::*;
    match *error {
        Empty => (1, 0, "", 0),
        Truncated { pc } => (2, pc, "", 0),
        UnknownOpcode { pc, byte } => (3, pc, "", byte.into()),
        NonFinite { pc } => (4, pc, "", 0),
        BadIndex { pc, table, index } => (5, pc, table, index),
        BadEnum { pc, name, value } => (6, pc, name, value.into()),
        NoReturn => (7, 0, "", 0),
        BadJump { pc, target } => (8, pc, "", target),
    }
}

fn project_error(error: &PlanError) -> ([u64; 8], [&str; 3]) {
    use PlanError::*;
    let mut labels = [""; 3];
    let mut words = [0; 8];
    let (tag, row, x, y): (u64, u32, u64, u64) = match *error {
        Truncated { needed, available } => (1, 0, needed as u64, available as u64),
        BadMagic => (2, 0, 0, 0),
        DeriveOrder { row, dependency } => (3, row, dependency.into(), 0),
        WrongEntry => (4, 0, 0, 0),
        WrongSurface { ref plan, host } => {
            labels = [plan, host, ""];
            (5, 0, 0, 0)
        }
        UnsupportedVersion(n) => (6, 0, n.into(), 0),
        FormatDigestMismatch { expected, actual } => (7, 0, expected, actual),
        UnadmittedTable { id, table } => {
            labels[0] = table;
            (8, 0, id.into(), 0)
        }
        TableDigestMismatch {
            table,
            expected,
            actual,
        } => {
            labels[0] = table;
            (9, 0, expected, actual)
        }
        BadCount(n) => (10, 0, n.into(), 0),
        BadUtf8 => (11, 0, 0, 0),
        TrailingBytes(n) => (12, 0, n as u64, 0),
        UnknownEnum {
            table,
            field,
            value,
        } => {
            labels = [table, field, ""];
            (13, 0, value.into(), 0)
        }
        BadReference { table, row, field } => {
            labels = [table, field, ""];
            (14, row, 0, 0)
        }
        BadCode {
            table,
            row,
            field,
            ref error,
        } => {
            let (kind, pc, name, value) = code_words(error);
            labels = [table, field, name];
            words[5..].copy_from_slice(&[kind.into(), pc as u64, value.into()]);
            (15, row, 0, 0)
        }
        UnknownValueTag(v) => (16, 0, v.into(), 0),
        NonFiniteValue => (17, 0, 0, 0),
        ValueTooDeep => (18, 0, 0, 0),
        RegionArms { region, kind, arms } => (19, region, kind as u64, arms.into()),
        ArmOwner { arm } => (20, arm, 0, 0),
        TimerWait { timer } => (21, timer, 0, 0),
        ZeroInterval { timer } => (22, timer, 0, 0),
        FrameTimer { timer } => (23, timer, 0, 0),
        MutationSlotOwned { mutation, slot } => (24, mutation, slot.into(), 0),
        MutationSlotType { mutation, slot } => (25, mutation, slot.into(), 0),
        FaceWeight { face, weight } => (26, face, weight.into(), 0),
        FaceStretch { face } => (27, face, 0, 0),
        FaceSource { face } => (28, face, 0, 0),
        DuplicateFace {
            family,
            face,
            weight,
            italic,
        } => {
            words[4] = italic.into();
            (29, family, face.into(), weight.into())
        }
        StackMembers { stack, members } => (30, stack, members.into(), 0),
        StackMember { member } => (31, member, 0, 0),
        GenericStacks => (32, 0, 0, 0),
        TooManyStacks(n) => (33, 0, n as u64, 0),
        SiteTooDeep { table, row } => {
            labels[0] = table;
            (34, row, 0, 0)
        }
        TypeCycle { ty } => (35, ty, 0, 0),
    };
    words[..4].copy_from_slice(&[tag, row.into(), x, y]);
    (words, labels)
}
