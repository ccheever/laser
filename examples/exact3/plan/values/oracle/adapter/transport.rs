// Pure marshalling. Keep the transport independent of Value::encode.
use alloc::vec::Vec;
use exact_plan::{Plan, TypesId, Value};

pub fn extent(n: usize) -> Option<u32> {
    u32::try_from(n).ok()
}
fn word(d: &mut Vec<u8>, v: u32) {
    d.extend(v.to_le_bytes())
}
fn blob(d: &mut Vec<u8>, s: &str) {
    word(d, extent(s.len()).expect("K transport length"));
    d.extend(s.as_bytes());
}
fn children(d: &mut Vec<u8>, x: &[Value], tag: u32) {
    let n = extent(x.len()).expect("K transport length");
    for v in x {
        append(d, v);
    }
    word(d, tag);
    word(d, n);
}
fn append(d: &mut Vec<u8>, v: &Value) {
    match v {
        Value::Number(n) => {
            word(d, 0);
            d.extend(n.to_bits().to_le_bytes());
        }
        Value::Bool(b) => {
            word(d, 1);
            word(d, *b as u32);
        }
        Value::HeapStr(_) | Value::InlineStr(_) => {
            word(d, if matches!(v, Value::HeapStr(_)) { 2 } else { 3 });
            blob(d, v.as_str().unwrap());
        }
        Value::Unit => word(d, 4),
        Value::Option(o) => {
            if let Some(v) = o {
                append(d, v);
            }
            word(d, 5);
            word(d, o.is_some() as u32);
        }
        Value::List(x) => children(d, x, 6),
        Value::Record(x) => children(d, x, 7),
    }
}
pub fn input(v: &Value) -> Vec<u8> {
    let mut d = Vec::new();
    append(&mut d, v);
    d
}
pub fn schema(plan: &Plan) -> Vec<u8> {
    let mut d = Vec::new();
    word(
        &mut d,
        extent(plan.types.len()).expect("K transport length"),
    );
    word(
        &mut d,
        extent(plan.fields.len()).expect("K transport length"),
    );
    for (i, t) in plan.types.iter().enumerate() {
        d.push(t.kind as u8);
        word(&mut d, t.elem.map_or(u32::MAX, |e| e.0));
        word(&mut d, t.fields.start);
        word(&mut d, t.fields.len);
        word(
            &mut d,
            plan.list_maximum(TypesId(i.try_into().unwrap()))
                .map_or(0, |n| n.get()),
        );
        blob(&mut d, plan.str(t.name));
    }
    for f in plan.fields.iter() {
        word(&mut d, f.ty.0);
        blob(&mut d, plan.str(f.name));
    }
    d
}
pub fn items(values: &[Value]) -> Vec<u8> {
    let mut bytes = Vec::new();
    children(&mut bytes, values, 6);
    bytes
}
