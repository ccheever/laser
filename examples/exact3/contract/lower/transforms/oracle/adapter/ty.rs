use contract_types::Ty;

// Wire discriminants match Ty declaration order. The projection elides
// payloads the consumer never reads, including the bounded-list limit.
pub(crate) fn ty_bytes(mut t: &Ty) -> Vec<u8> {
    let mut b = Vec::new();
    loop {
        match t {
            Ty::Option(inner) => {
                b.push(7);
                t = inner;
                continue;
            }
            Ty::List(inner) => {
                b.push(8);
                t = inner;
                continue;
            }
            Ty::BoundedList(inner, _) => {
                b.push(9);
                t = inner;
                continue;
            }
            Ty::Enum(cases) => {
                b.push(0);
                for s in cases {
                    b.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
                    b.extend(s.as_bytes());
                }
            }
            Ty::Id(..) => b.push(1),
            Ty::TaggedEnum(_) => b.push(2),
            Ty::Number => b.push(3),
            Ty::String => b.push(4),
            Ty::Bool => b.push(5),
            Ty::Unit => b.push(6),
            Ty::Record(name) => {
                b.push(10);
                b.extend(name.as_bytes());
            }
            Ty::Action(_) => b.push(11),
            Ty::Unknown => b.push(12),
        }
        return b;
    }
}
