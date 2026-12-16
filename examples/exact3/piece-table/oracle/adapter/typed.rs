// Borrow the caller's types directly. Keep every key and propagate every
// variant without interpreting a row or invoking the TOML serializer.
fn span(bytes: &mut Vec<u8>, value: &str) -> Result<u64, &'static str> {
    let start = bytes.len();
    if start.saturating_add(value.len()) > u32::MAX as usize {
        return Err("piece table exceeds ABI capacity");
    }
    bytes.extend_from_slice(value.as_bytes());
    Ok((value.len() as u64) << 32 | start as u64)
}
pub fn ceiling(row: toml::Table) -> Result<Option<usize>, &'static str> {
    use toml::Value;
    const FULL: &str = "piece table exceeds ABI capacity";
    let mut stack: Vec<_> = row.iter().map(|(k, v)| (0u64, k.as_str(), v)).collect();
    let mut fields = Vec::new();
    let mut bytes = Vec::new();
    while let Some((parent, key, value)) = stack.pop() {
        let id = (fields.len() / 4 + 1) as u64;
        let name = span(&mut bytes, key)?;
        let (kind, payload) = match value {
            Value::String(s) => (1, span(&mut bytes, s)?),
            Value::Integer(n) => (2, *n as u64),
            Value::Array(a) => {
                stack.extend(a.iter().rev().map(|v| (id, "", v)));
                (3, 0)
            }
            Value::Table(t) => {
                stack.extend(t.iter().map(|(k, v)| (id, k.as_str(), v)));
                (4, 0)
            }
            Value::Float(f) => (8, f.to_bits()),
            Value::Boolean(b) => (9, u64::from(*b)),
            Value::Datetime(d) => {
                use toml::value::Offset;
                let date = d.date.map_or(0, |v| {
                    (u64::from(v.year) << 16) | (u64::from(v.month) << 8) | u64::from(v.day)
                });
                let mut bits = d.time.map_or(0, |v| {
                    u64::from(v.hour)
                        | (u64::from(v.minute) << 5)
                        | (v.second.map_or(0, |n| u64::from(n) + 1) << 11)
                        | (v.nanosecond.map_or(0, |n| u64::from(n) + 1) << 32)
                });
                let tag = match d.offset {
                    Some(Offset::Z) => {
                        bits |= 1 << 30;
                        13
                    }
                    Some(Offset::Custom { minutes }) => {
                        bits |= (2 << 30) | (((1440 + i32::from(minutes)) as u64) << 18);
                        13
                    }
                    None if d.time.is_none() => 10,
                    None if d.date.is_none() => 11,
                    None => 12,
                };
                (tag | (date << 32), bits)
            }
        };
        fields.extend([parent, name, kind, payload]);
    }
    let count = (fields.len() / 4 + 2).checked_mul(16).ok_or(FULL)?;
    u32::try_from(count).map_err(|_| FULL)?;
    let mut dst = [0; 128];
    let n = k::pt_typed(&fields, &bytes, &mut vec![0; count], &mut dst).unwrap();
    if n == u64::MAX {
        return Err(FULL);
    }
    let s = std::str::from_utf8(&dst[..n as u32 as usize]).unwrap();
    match n >> 32 {
        0 if s.is_empty() => Ok(None),
        0 => Ok(Some(s.parse().unwrap())),
        _ if s == "ceiling sum must fit a nonnegative count" => {
            Err("ceiling sum must fit a nonnegative count")
        }
        _ if s == "state a nonnegative base and distinct [integer, reason] growths" => {
            Err("state a nonnegative base and distinct [integer, reason] growths")
        }
        _ => Err(FULL),
    }
}
