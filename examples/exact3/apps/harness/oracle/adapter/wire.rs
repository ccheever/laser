fn encode(v: &Value, b: &mut Vec<u8>) {
    match v {
        Value::Number(x) => {
            b.push(2);
            b.extend(x.to_le_bytes());
        }
        Value::Bool(x) => b.push(if *x { 6 } else { 5 }),
        Value::List(items) | Value::Record(items) => {
            b.push(if matches!(v, Value::List(_)) { 4 } else { 3 });
            for i in items.iter() {
                encode(i, b)
            }
            b.push(0)
        }
        _ => {
            if let Some(s) = v.as_str() {
                b.push(1);
                b.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
                b.extend(s.as_bytes())
            } else {
                b.push(7)
            }
        }
    }
}
fn read<'a>(b: &mut &'a [u8]) -> Value {
    let t = b[0];
    *b = &b[1..];
    match t {
        1 => {
            let n = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
            let v = Value::str(std::str::from_utf8(&b[4..4 + n]).unwrap());
            *b = &b[4 + n..];
            v
        }
        2 => {
            let n = f64::from_le_bytes(b[..8].try_into().unwrap());
            *b = &b[8..];
            Value::Number(n)
        }
        3 | 4 => {
            let mut items = vec![];
            while b[0] != 0 {
                items.push(read(b))
            }
            *b = &b[1..];
            if t == 3 {
                Value::record(items)
            } else {
                Value::list(items)
            }
        }
        5 | 6 => Value::Bool(t == 6),
        11 => {
            let md = read(b);
            Value::list(
                markdown_to_blocks(md.as_str().unwrap())
                    .into_iter()
                    .map(|x| {
                        Value::record(vec![
                            Value::str(&x.id),
                            Value::str(&x.kind),
                            Value::str(&x.lang),
                            Value::str(&x.body),
                        ])
                    })
                    .collect(),
            )
        }
        _ => panic!("invalid K output {t}"),
    }
}
