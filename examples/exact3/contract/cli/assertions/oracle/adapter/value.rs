pub(crate) fn prefix(value: &Value) -> Vec<u8> {
    fn append(value: &Value, bytes: &mut Vec<u8>) {
        match value {
            Value::Number(x) => {
                bytes.push(0);
                bytes.extend_from_slice(&x.to_bits().to_le_bytes());
            }
            Value::Bool(b) => bytes.extend_from_slice(&[1, *b as u8]),
            Value::InlineStr(_) | Value::HeapStr(_) => {
                let s = value.as_str().unwrap();
                bytes.push(2);
                bytes.extend_from_slice(&u32::try_from(s.len()).unwrap().to_le_bytes());
                bytes.extend_from_slice(s.as_bytes());
            }
            Value::Option(None) => bytes.push(3),
            Value::Unit => bytes.push(4),
            Value::Option(Some(inner)) => {
                bytes.push(5);
                append(inner, bytes);
            }
            Value::Record(xs) | Value::List(xs) => {
                bytes.push(if matches!(value, Value::Record(_)) {13} else {14});
                bytes.extend_from_slice(&u32::try_from(xs.len()).unwrap().to_le_bytes());
                for x in xs.iter() { append(x, bytes); }
            }
        }
    }
    let mut bytes = Vec::new();
    append(value, &mut bytes);
    bytes
}
