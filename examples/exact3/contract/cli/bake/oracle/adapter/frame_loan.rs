use exact_plan::{RegionKind, Value};
pub fn pack(kind: RegionKind, start: u32, len: u32, v: &Value, list: bool) -> Vec<u8> {
    let (tag, n) = match v {
        Value::Bool(false) => (1, 0),
        Value::Bool(true) => (2, 0),
        Value::Option(None) => (3, 0),
        Value::Option(Some(_)) => (4, 0),
        Value::List(items) => (5, items.len().try_into().unwrap()),
        _ => (0, 0),
    };
    [kind as u32, start, len, tag, n, list as u32]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect()
}
