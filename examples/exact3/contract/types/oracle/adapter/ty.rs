// Structural transport. A string and every vector have a u32 byte or
// element count. Action wildcards carry a separate presence bit.
pub(crate) fn args(types: &[crate::Ty]) -> Vec<u8> {
    use crate::Ty;
    fn word(v: &mut Vec<u8>, n: usize) {
        v.extend(u32::try_from(n).unwrap().to_le_bytes());
    }
    fn text(v: &mut Vec<u8>, s: &str) {
        word(v, s.len());
        v.extend_from_slice(s.as_bytes());
    }
    let mut v = Vec::new();
    let mut stack: Vec<_> = types.iter().rev().collect();
    while let Some(t) = stack.pop() {
        match t {
            Ty::Enum(xs) => {
                v.push(0);
                word(&mut v, xs.len());
                for x in xs {
                    text(&mut v, x);
                }
            }
            Ty::Id(s, c) => {
                v.push(1);
                text(&mut v, s);
                v.push(*c as u8);
            }
            Ty::TaggedEnum(s) => {
                v.push(2);
                text(&mut v, s);
            }
            Ty::Number => v.push(3),
            Ty::String => v.push(4),
            Ty::Bool => v.push(5),
            Ty::Unit => v.push(6),
            Ty::Option(child) => {
                v.push(7);
                stack.push(child);
            }
            Ty::List(child) => {
                v.push(8);
                stack.push(child);
            }
            Ty::BoundedList(child, n) => {
                v.push(9);
                v.extend(n.to_le_bytes());
                stack.push(child);
            }
            Ty::Record(s) => {
                v.push(10);
                text(&mut v, s);
            }
            Ty::Action(params) => {
                v.push(11);
                v.push(params.is_some() as u8);
                if let Some(xs) = params {
                    word(&mut v, xs.len());
                    stack.extend(xs.iter().rev());
                }
            }
            Ty::Unknown => v.push(12),
        }
    }
    v
}

// Convert the K projection into the borrowed API's return type. Each
// row has already been selected and decoded by K, including arities.
pub(crate) fn materialize(data: &[u8], rows: &[u32]) -> Box<[crate::Ty]> {
    use crate::Ty;
    use contract_syntax::IdCarrier;
    let mut types: Vec<Ty> = Vec::new();
    let mut names = Vec::new();
    for r in rows.chunks_exact(4).rev() {
        let start = r[1] as usize;
        let n = r[2] as usize;
        let text = || {
            std::str::from_utf8(&data[start..start + n])
                .unwrap()
                .to_owned()
        };
        let t = match r[0] {
            0 => Ty::Enum((0..n).map(|_| names.pop().unwrap()).collect()),
            1 => Ty::Id(
                text(),
                match r[3] {
                    0 => IdCarrier::String,
                    1 => IdCarrier::Number,
                    _ => unreachable!(),
                },
            ),
            2 => Ty::TaggedEnum(text()),
            3 => Ty::Number,
            4 => Ty::String,
            5 => Ty::Bool,
            6 => Ty::Unit,
            7 => Ty::Option(Box::new(types.pop().unwrap())),
            8 => Ty::List(Box::new(types.pop().unwrap())),
            9 => Ty::BoundedList(Box::new(types.pop().unwrap()), r[3]),
            10 => Ty::Record(text()),
            11 => Ty::Action((r[3] != 0).then(|| (0..n).map(|_| types.pop().unwrap()).collect())),
            12 => Ty::Unknown,
            13 => {
                names.push(text());
                continue;
            }
            _ => unreachable!(),
        };
        types.push(t);
    }
    assert!(names.is_empty());
    types.reverse();
    types.into_boxed_slice()
}
