// Only materialize the Rust caller's Value. The base reader supplies
// the token tags, exact number bits and unescaped key and value bytes.
fn at_cargo_value(raw: &[u8]) -> serde_json::Value {
    use crate::at_bridge as k;
    use serde_json::Value;
    let mut state = [0; 135];
    let mut frames = Vec::<(Value, Option<String>)>::new();
    let mut result = None;
    loop {
        let tag = k::base_pull(raw, &mut state).unwrap();
        let bits = state[5] as u64 | ((state[6] as u64) << 32);
        let text = || {
            let mut bytes = vec![0; (state[4]-state[3]) as usize];
            let size = k::base_unquote(raw, state[3], &mut [0], &mut bytes).unwrap();
            bytes.truncate(usize::try_from(size).unwrap());
            String::from_utf8(bytes).unwrap()
        };
        let value = match tag {
            0 => return result.unwrap(),
            1 => { frames.push((Value::Array(Vec::new()), None)); continue; }
            3 => { frames.push((Value::Object(serde_json::Map::new()), None)); continue; }
            2 | 4 => frames.pop().unwrap().0,
            5 => { frames.last_mut().unwrap().1 = Some(text()); continue; }
            6 => Value::String(text()),
            7 => Value::Null,
            8 => Value::Bool(true),
            9 => Value::from(bits),
            10 => Value::from(bits as i64),
            11 => Value::Number(serde_json::Number::from_f64(f64::from_bits(bits)).unwrap()),
            12 => Value::Bool(false),
            _ => unreachable!("K validated this row before publishing its span"),
        };
        match frames.last_mut() {
            None => result = Some(value),
            Some((Value::Array(values), _)) => values.push(value),
            Some((Value::Object(map), key)) => { map.insert(key.take().unwrap(), value); }
            _ => unreachable!(),
        }
    }
}

pub(super) fn cargo_messages(output: &str) -> impl Iterator<Item = serde_json::Value> + '_ {
    let mut cursor = [0; 3];
    std::iter::from_fn(move || {
        let action = crate::at_bridge::at_cargo_row(output.as_bytes(), &mut cursor).unwrap();
        match action {
            1 => None,
            2 => Some(at_cargo_value(&output.as_bytes()[cursor[1] as usize..cursor[2] as usize])),
            _ => unreachable!("invalid Cargo cursor"),
        }
    })
}
