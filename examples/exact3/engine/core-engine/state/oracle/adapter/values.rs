use exact_plan::Value;

// Borrowed value projection for the journal and shared evaluator atom writer.
pub fn encode(value: &Value, bytes: &mut Vec<u8>) {
    match value {
        Value::Number(x) => {
            bytes.push(0);
            bytes.extend(x.to_le_bytes());
        }
        Value::Bool(x) => bytes.extend([1, *x as u8]),
        s @ exact_plan::str_value!() => {
            let text = s.text().as_bytes();
            bytes.push(2);
            bytes.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
            bytes.extend(text);
        }
        Value::Option(None) => bytes.push(3),
        Value::Unit => bytes.push(4),
        Value::Option(Some(x)) => {
            bytes.push(5);
            encode(x, bytes);
        }
        Value::Record(xs) | Value::List(xs) => {
            bytes.push(if matches!(value, Value::Record(_)) {
                13
            } else {
                14
            });
            bytes.extend(u32::try_from(xs.len()).unwrap().to_le_bytes());
            for x in xs.iter() {
                encode(x, bytes);
            }
        }
    }
}
