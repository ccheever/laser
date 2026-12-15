// Construct the foreign return type from K rows. The adapter never scans JSON.
fn native_value(raw: &[u8]) -> std::result::Result<Value, String> {
    fn unpack(rows: &[u64], text: &[u8], i: &mut usize) -> Value {
        let header = rows[2 * *i];
        let bits = rows[2 * *i + 1];
        let end = (header >> 32) as usize;
        *i += 1;
        match header as u32 {
            1 => {
                let mut a = Vec::new();
                while *i < end {
                    a.push(unpack(rows, text, i));
                }
                Value::Array(a)
            }
            3 => {
                let mut o = serde_json::Map::new();
                while *i < end {
                    let Value::String(k) = unpack(rows, text, i) else {
                        unreachable!()
                    };
                    o.insert(k, unpack(rows, text, i));
                }
                Value::Object(o)
            }
            5 | 6 => Value::String(
                std::str::from_utf8(&text[bits as u32 as usize..(bits >> 32) as usize])
                    .unwrap()
                    .into(),
            ),
            7 => Value::Null,
            8 => true.into(),
            9 => bits.into(),
            10 => (bits as i64).into(),
            11 => f64::from_bits(bits).into(),
            12 => false.into(),
            _ => unreachable!(),
        }
    }
    let mut text = vec![0; raw.len() + 256];
    let mut rows = vec![0; 2 * raw.len()];
    let r = device_ffi::at_simulator_value(raw, &mut rows, &mut text).unwrap();
    match r >> 32 {
        0 => Ok(unpack(&rows, &text, &mut 0)),
        1 => Err(String::from_utf8(text[..r as u32 as usize].to_vec()).unwrap()),
        _ => Err("simulator value storage refused".into()),
    }
}
