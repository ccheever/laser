fn dt_tape(v: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    let mut todo = vec![v];
    while let Some(node) = todo.pop() {
        match node {
            Value::Number(x) => {
                out.push(0);
                out.extend(x.to_bits().to_le_bytes());
            }
            Value::Bool(false) => out.push(1),
            Value::Bool(true) => out.push(2),
            Value::InlineStr(_) | Value::HeapStr(_) => {
                let s = node.as_str().unwrap();
                out.push(3);
                out.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
                out.extend(s.as_bytes());
            }
            Value::Unit => out.push(4),
            Value::Option(None) => out.push(5),
            Value::Option(Some(x)) => {
                out.push(6);
                todo.push(x);
            }
            Value::List(items) | Value::Record(items) => {
                out.push(if matches!(node, Value::List(_)) { 7 } else { 8 });
                out.extend(u32::try_from(items.len()).unwrap().to_le_bytes());
                todo.extend(items.iter().rev());
            }
        }
    }
    out
}

pub fn value(v: &Value) -> String {
    let tape = dt_tape(v);
    let mut dst = vec![0; tape.len() * 6];
    let mut frames = vec![0; tape.len()];
    let n = crate::dt_ffi::dt_observe_value(&tape, &mut frames, &mut dst).unwrap();
    assert!(n != 0);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

pub fn quote(s: &str) -> String {
    value(&Value::str(s))
}

pub fn number(n: f64) -> String {
    value(&Value::Number(n))
}
