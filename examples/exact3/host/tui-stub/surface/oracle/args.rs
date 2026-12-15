// Flatten the stock Plan value for comparison with the K borrow format.
#[derive(Debug, Default)]
struct ArgAnswer {
    code: u32,
    progress: [u64; 4],
    heads: Vec<u64>,
    data: Vec<u64>,
    text: Vec<u8>,
}
fn arg_answer(input: &[u8], arity: u32) -> ArgAnswer {
    use exact_plan::{PlanError as E, Value as V};
    let mut r = exact_plan::bytes::Reader::new(input);
    let mut out = ArgAnswer::default();
    let result = V::decode(&mut r);
    out.progress[0] = r.position() as u64;
    let value = match result {
        Ok(v) => v,
        Err(e) => {
            let (code, x, y) = match e {
                E::Truncated { needed, available } => (1, needed as u64, available as u64),
                E::BadCount(n) => (10, n as u64, 0),
                E::BadUtf8 => (11, 0, 0),
                E::UnknownValueTag(t) => (16, t as u64, 0),
                E::NonFiniteValue => (17, 0, 0),
                E::ValueTooDeep => (18, 0, 0),
                _ => panic!("{e:?}"),
            };
            out.code = code;
            out.progress[1] = x;
            out.progress[2] = y;
            return out;
        }
    };
    let mut nodes: Vec<&V> = match &value {
        V::List(items) => items.iter().collect(),
        other => vec![other],
    };
    out.progress[3] = nodes.len() as u64;
    if nodes.len() != arity as usize {
        out.code = u32::MAX - 1;
        return out;
    }
    let mut cursor = 0;
    while cursor < nodes.len() {
        let v = nodes[cursor];
        let first = nodes.len() as u64;
        let (tag, n, data) = match v {
            V::Number(x) => (0u64, 0, x.to_bits()),
            V::Bool(x) => (1, 0, u64::from(*x)),
            V::InlineStr(_) | V::HeapStr(_) => {
                let start = out.text.len();
                let s = v.as_str().unwrap();
                out.text.extend_from_slice(s.as_bytes());
                (2, s.len(), start as u64)
            }
            V::Unit => (3, 0, 0),
            V::Option(None) => (4, 0, 0),
            V::Option(Some(inner)) => {
                nodes.push(inner);
                (5, 1, first)
            }
            V::List(items) | V::Record(items) => {
                nodes.extend(items.iter());
                (
                    if matches!(v, V::List(_)) { 6 } else { 7 },
                    items.len(),
                    first,
                )
            }
        };
        out.heads.push((tag << 32) | n as u64);
        out.data.push(data);
        cursor += 1;
    }
    out.progress[1] = nodes.len() as u64;
    out.progress[2] = out.text.len() as u64;
    out
}
