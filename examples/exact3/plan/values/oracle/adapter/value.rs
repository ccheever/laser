use alloc::collections::BTreeMap;
use plan_values_k as k;

fn output(mut call: impl FnMut(&mut [u8]) -> u32) -> Vec<u8> {
    let mut bytes = vec![0; 256];
    let n = call(&mut bytes);
    assert_ne!(n, u32::MAX);
    if n as usize > bytes.len() {
        bytes.resize(n as usize, 0);
        assert_eq!(call(&mut bytes), n);
    }
    bytes.truncate(n as usize);
    bytes
}

fn render(v: &Value, op: u32) -> Vec<u8> {
    let input = tx::input(v);
    output(|dst| k::plan_values_call(op, 0, &input, &[], &[], dst).unwrap())
}

impl core::fmt::Debug for Value {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let b = render(self, if f.alternate() { 3 } else { 2 });
        f.write_str(core::str::from_utf8(&b).unwrap())
    }
}
impl PartialEq for Value {
    fn eq(&self, other: &Value) -> bool {
        k::plan_values_call(8, 0, &tx::input(self), &[], &tx::input(other), &mut []).unwrap() == 1
    }
}

fn shape(op: u32, p: &Plan, ty: TypesId, v: &Value, other: &[u8]) -> u32 {
    let n = k::plan_values_call(op, ty.0, &tx::input(v), &tx::schema(p), other, &mut []).unwrap();
    assert_ne!(
        n,
        if op == 4 { u32::MAX - 1 } else { u32::MAX },
        "invalid plan type"
    );
    n
}
pub(crate) fn mismatch(p: &Plan, v: &Value, ty: TypesId) -> String {
    let input = tx::input(v);
    let schema = tx::schema(p);
    String::from_utf8(output(|dst| {
        k::plan_values_call(7, ty.0, &input, &schema, &[], dst).unwrap()
    }))
    .unwrap()
}
#[allow(missing_docs)]
impl Plan {
    pub fn field_index(&self, ty: TypesId, name: &str) -> Option<usize> {
        let n = shape(4, self, ty, &Value::Unit, name.as_bytes());
        (n != u32::MAX).then_some(n as usize)
    }
}

// The K event stream already records all sharing decisions. Reconstruct
// the public Rust enum and reference carriers at the ABI boundary.
fn materialize(events: &[u8]) -> Value {
    let mut holds = BTreeMap::<u64, Value>::new();
    let mut stack = Vec::new();
    let mut src = Reader::new(events);
    while !src.is_empty() {
        let tag = src.u8().unwrap();
        let key = if matches!(tag, 2 | 5 | 6 | 7) {
            src.u64().unwrap()
        } else {
            0
        };
        let v = match tag {
            0 => Value::Number(f64::from_bits(src.u64().unwrap())),
            1 => Value::Bool(src.u8().unwrap() != 0),
            2 | 3 => {
                let n = src.u32().unwrap();
                let s = core::str::from_utf8(src.bytes(n as usize).unwrap()).unwrap();
                if tag == 3 {
                    Value::InlineStr(InlineStr::new(s).unwrap())
                } else {
                    holds
                        .entry(key)
                        .or_insert_with(|| Value::HeapStr(HeapStr(Str::from(s))))
                        .clone()
                }
            }
            4 => Value::Unit,
            5 if key == 0 => Value::NONE,
            5 => Value::some(stack.pop().unwrap()),
            6 | 7 => {
                let len = src.u32().unwrap() as usize;
                let range = stack.len() - len..;
                let items = stack.drain(range);
                holds
                    .entry(key)
                    .or_insert_with(|| {
                        if tag == 6 {
                            Value::List(items.into())
                        } else {
                            Value::Record(items.into())
                        }
                    })
                    .clone()
            }
            _ => unreachable!(),
        };
        stack.push(v);
    }
    assert_eq!(stack.len(), 1);
    stack.pop().unwrap()
}

fn read(
    r: &mut Reader<'_>,
    nodes: u64,
    text: u64,
    exact: bool,
) -> Result<Option<Value>, PlanError> {
    let mut view = r.clone();
    let data = view.bytes(view.remaining())?;
    let mut status = [0; 6];
    let events = output(|dst| {
        k::plan_values_decode_abi(data, nodes, text, exact, &mut status, dst).unwrap()
    });
    let [pos, code, x, y, _, _] = status;
    r.bytes(pos.try_into().unwrap())?;
    match code {
        0 => Ok(Some(materialize(&events))),
        1 => Err(PlanError::Truncated {
            needed: x.try_into().unwrap(),
            available: y.try_into().unwrap(),
        }),
        10 => Err(PlanError::BadCount(x.try_into().unwrap())),
        11 => Err(PlanError::BadUtf8),
        12 => Err(PlanError::TrailingBytes(x.try_into().unwrap())),
        16 => Err(PlanError::UnknownValueTag(x.try_into().unwrap())),
        17 => Err(PlanError::NonFiniteValue),
        18 => Err(PlanError::ValueTooDeep),
        99 => Ok(None),
        _ => panic!("K storage refusal {code}"),
    }
}
#[allow(missing_docs)]
impl Value {
    pub fn conforms(&self, p: &Plan, ty: TypesId) -> bool {
        shape(5, p, ty, self, &[]) == 1
    }
    pub fn typed(&self, p: &Plan, ty: TypesId) -> bool {
        shape(6, p, ty, self, &[]) == 1
    }
    pub fn encode(&self, w: &mut Writer) {
        w.bytes(&self.to_bytes())
    }
    pub fn to_bytes(&self) -> Vec<u8> {
        render(self, 0)
    }
    pub fn decode(r: &mut Reader<'_>) -> Result<Value, PlanError> {
        Ok(read(r, u64::MAX, u64::MAX, false)?.unwrap())
    }
    pub fn from_bytes(b: &[u8]) -> Result<Value, PlanError> {
        Ok(read(&mut Reader::new(b), u64::MAX, u64::MAX, true)?.unwrap())
    }
    pub fn from_bytes_bounded(
        b: &[u8],
        (nodes, text): (u64, usize),
    ) -> Result<Option<Value>, PlanError> {
        read(&mut Reader::new(b), nodes, text as u64, true)
    }
}
#[allow(missing_docs)]
pub fn push_json_number(n: f64, out: &mut String) {
    untyped_json(&Value::Number(n), out)
}
#[allow(missing_docs)]
pub fn quote_json(s: &str, out: &mut String) {
    let b = output(|dst| k::plan_values_call(9, 0, s.as_bytes(), &[], &[], dst).unwrap());
    out.push_str(core::str::from_utf8(&b).unwrap());
}
#[allow(missing_docs)]
pub fn untyped_json(v: &Value, out: &mut String) {
    out.push_str(core::str::from_utf8(&render(v, 1)).unwrap());
}

pub(crate) fn shared_debug(
    v: &Value,
    text: bool,
    f: &mut core::fmt::Formatter<'_>,
) -> core::fmt::Result {
    let b = render(
        v,
        if text {
            12
        } else if f.alternate() {
            11
        } else {
            10
        },
    );
    f.write_str(core::str::from_utf8(&b).unwrap())
}
