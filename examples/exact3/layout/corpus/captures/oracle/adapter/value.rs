#[cfg(test)]
pub fn control(value: &serde_json::Value) -> Result<Vec<u8>, String> {
    use serde_json::Value;
    let properties = value.get("properties").is_some();
    let items = value[if properties {
        "properties"
    } else {
        "documents"
    }]
    .as_array()
    .ok_or("missing rows")?;
    let mut data = Vec::new();
    let mut ends = Vec::new();
    let mut push = |v: &Value| -> Result<(), String> {
        data.extend_from_slice(v.as_str().ok_or("expected string")?.as_bytes());
        ends.push(u32::try_from(data.len()).map_err(|_| "control tape full")?);
        Ok(())
    };
    for item in items {
        if properties {
            push(&item[0])?;
            push(&item[1])?;
        } else {
            push(item)?;
        }
    }
    let mut dst = vec![0; (64 + data.len() + ends.len() * 5).min(u32::MAX as usize)];
    loop {
        let n = if properties {
            k::lc_browser_properties(
                &data,
                &ends,
                &mut vec![0; data.len() + ends.len() * 2],
                &mut vec![0; ends.len() * 2],
                &mut dst,
            )
        } else {
            k::lc_browser_request(
                &data,
                &ends,
                ends.len().try_into().unwrap(),
                false,
                &mut dst,
            )
        }
        .unwrap();
        if n == -1 {
            grow(&mut dst)?;
            continue;
        }
        dst.truncate(usize::try_from(n).map_err(|_| "invalid control request")?);
        return Ok(dst);
    }
}

#[cfg(test)]
pub fn control_value(s: &str) -> Result<serde_json::Value, String> {
    use serde_json::Value;
    let mut tags = vec![0; s.len()];
    let mut words = vec![0; s.len()];
    let mut text = vec![0; s.len()];
    let n = k::lc_browser_value(s.as_bytes(), &mut tags, &mut words, &mut text).unwrap();
    if n < 0 {
        return Err(invalid(s));
    }
    fn convert(
        events: &mut std::iter::Peekable<impl Iterator<Item = (u8, u64)>>,
        text: &[u8],
    ) -> Value {
        let (tag, bits) = events.next().unwrap();
        match tag {
            1 => {
                let mut a = Vec::new();
                while events.peek().unwrap().0 != 2 {
                    a.push(convert(events, text))
                }
                events.next();
                Value::Array(a)
            }
            3 => {
                let mut m = serde_json::Map::new();
                while events.peek().unwrap().0 != 4 {
                    let Value::String(key) = convert(events, text) else {
                        unreachable!()
                    };
                    m.insert(key, convert(events, text));
                }
                events.next();
                Value::Object(m)
            }
            5 | 6 => {
                let at = bits as u32 as usize;
                Value::String(
                    String::from_utf8(text[at..at + (bits >> 32) as usize].to_vec()).unwrap(),
                )
            }
            7 => Value::Null,
            8 | 12 => Value::Bool(tag == 8),
            9 => Value::from(bits),
            10 => Value::from(bits as i64),
            11 => Value::from(f64::from_bits(bits)),
            _ => unreachable!(),
        }
    }
    let mut events = tags.into_iter().zip(words).take(n as usize).peekable();
    let result = convert(&mut events, &text);
    assert!(events.next().is_none());
    Ok(result)
}
