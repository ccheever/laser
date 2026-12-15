// Generic sink for K events. The publisher requires a serde_json::Value.
// No key spelling, optional field, JSON syntax or number parsing lives here.
fn host_value(input: &[u8]) -> Option<serde_json::Value> {
    use serde_json::Value;
    let mut state = [0u32; 135];
    let mut bytes = vec![0; input.len()];
    let mut stack: Vec<(Value, Option<String>)> = Vec::new();
    let mut root = None;
    loop {
        let tag = k::web_control_token(input, &mut state, &mut bytes).ok()?;
        let text = || String::from_utf8(bytes[..state[5] as usize].to_vec()).ok();
        let value = match tag {
            0 => return root,
            1 | 3 => {
                let container = if tag == 1 {
                    Value::Array(Vec::new())
                } else {
                    Value::Object(Default::default())
                };
                stack.push((container, None));
                continue;
            }
            2 | 4 => stack.pop()?.0,
            5 => {
                stack.last_mut()?.1 = Some(text()?);
                continue;
            }
            6 => Value::String(text()?),
            9 => Value::from((u64::from(state[6]) << 32) | u64::from(state[5])),
            _ => return None,
        };
        match stack.last_mut() {
            Some((Value::Array(a), _)) => a.push(value),
            Some((Value::Object(m), key)) => {
                m.insert(key.take()?, value);
            }
            None => root = Some(value),
            _ => return None,
        }
    }
}
