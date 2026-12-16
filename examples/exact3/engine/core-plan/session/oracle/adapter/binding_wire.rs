// Match the evaluator's public error numbers. A reader or a question is
// an outer frame, not the leaf it wraps.
fn binding_status(error: Option<&exact_core_eval::Trap>) -> u32 {
    use exact_core_eval::Trap::*;
    let Some(error) = error else { return 0 };
    match error {
        Malformed {..} => 1,
        StackUnderflow {..} => 2,
        UnwrapNone {..} => 3,
        TypeMismatch {..} => 4,
        WriteNotDeclared {..} => 5,
        BadParam {..} => 6,
        BadScope {..} => 7,
        BadField {..} => 8,
        BadJump {..} => 9,
        StringTooLong {..} => 10,
        CallDepth {..} => 11,
        ValueTooLarge {..} => 12,
        ValueTooDeep {..} => 13,
        IterationLimit {..} => 14,
        RangeCount {..} => 15,
        PathParameter {..} => 16,
        Arity {..} => 17,
        CallLimit {..} => 18,
        NonFiniteKey {..} => 19,
        NoResult => 20,
        NonFiniteSourceArgument {pc: Some(_), ..} => 21,
        Constraint(_) => 22,
        SlotValue {..} => 23,
        MissingCapability {..} => 24,
        NonFiniteSourceArgument {pc: None, ..} => 25,
        Reader {..} => 26,
        Question {..} => 27,
    }
}

fn binding_field(field: exact_core::scene_delta::Field) -> (u32, u32) {
    use exact_core::scene_delta::Field::*;
    match field {
        HostStyle(_) => (0, 0),
        Border {..} => (1, 0),
        Text => (2, 0),
        Role => (3, 0),
        Heading => (4, 0),
        Style(..) => (5, 0),
        String(kind) => (6, kind as u32),
        Column(..) => (7, 0),
    }
}
