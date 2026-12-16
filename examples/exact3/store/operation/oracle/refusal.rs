fn ty(t: Type) -> u64 {
    match t {
        Type::Text => 1,
        Type::Int => 2,
        Type::Bool => 3,
    }
}
fn error(r: Refusal) -> u64 {
    use Kind::*;
    let kind = match r.kind {
        Magic => 1,
        Digest => 2,
        Header => 3,
        Encoding => 4,
        TrailingBytes => 5,
        Limit { what, found, bound } => {
            6 | ((what as u64 + 1) << 16) | ((bound as u64) << 20) | ((found as u64) << 32)
        }
        Param => 7,
        Code => 8,
        UnboundSlot => 9,
        Collection => 10,
        Arity => 11,
        EmptySet => 12,
        FieldOrder => 13,
        SlotOrder => 14,
        ReadAfterSet => 15,
        StackUnderflow => 16,
        StackNotEmpty => 17,
        Operand { expected, found } => 18 | (ty(expected) << 20) | (ty(found) << 32),
    };
    kind | (r.at.map_or(0, |x| x as u64 + 1) << 8)
}
