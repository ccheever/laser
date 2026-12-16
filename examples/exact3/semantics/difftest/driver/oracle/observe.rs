pub fn value(v: &Value) -> String {
    const PART: usize = 256;
    let mut dst = [0; PART * 6 + 2];
    let mut out = Vec::new();
    let mut stack = Vec::new();
    let mut node = v;
    let mut job = [0u64; 2];
    loop {
        let mut part = "";
        let (tag, payload) = match node {
            Value::Number(x) => (0, x.to_bits()),
            Value::Bool(false) => (1, 0),
            Value::Bool(true) => (2, 0),
            Value::InlineStr(_) | Value::HeapStr(_) => {
                let s = node.as_str().unwrap();
                let rest = &s[job[1] as usize..];
                let mut end = rest.len().min(PART);
                while !rest.is_char_boundary(end) { end -= 1; }
                part = &rest[..end];
                (3, s.len() as u64)
            }
            Value::Unit => (4, 0),
            Value::Option(None) => (5, 0),
            Value::Option(Some(_)) => (6, 0),
            Value::List(items) => (7, items.len() as u64),
            Value::Record(items) => (8, items.len() as u64),
        };
        let n = crate::dt_ffi::dt_observe_next(tag, payload, part.as_bytes(), &mut job, &mut dst).unwrap();
        assert!(n >= 0);
        out.extend_from_slice(&dst[..n as usize]);
        match job[0] {
            1 => continue,
            2 => {
                stack.push((node, job));
                node = match node {
                    Value::Option(Some(child)) => child,
                    Value::List(items) | Value::Record(items) => &items[job[1] as usize],
                    _ => unreachable!(),
                };
                job = [0; 2];
            }
            3 => match stack.pop() {
                Some(parent) => (node, job) = parent,
                None => return String::from_utf8(out).unwrap(),
            },
            _ => unreachable!(),
        }
    }
}

pub fn quote(s: &str) -> String {
    value(&Value::str(s))
}

pub fn number(n: f64) -> String {
    value(&Value::Number(n))
}
