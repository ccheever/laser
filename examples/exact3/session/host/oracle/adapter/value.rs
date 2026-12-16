// Transport the public Value shape without serializing it to JSON.
fn string(b: &mut Vec<u8>, tag: u8, s: &str) {
    b.push(tag);
    b.extend_from_slice(&u32::try_from(s.len()).unwrap().to_le_bytes());
    b.extend_from_slice(s.as_bytes());
}
pub fn pack(b: &mut Vec<u8>, work: &serde_json::Value) {
    pack_with(b, work, &mut str::to_owned)
}
pub fn pack_with<'a>(
    b: &mut Vec<u8>,
    work: &'a serde_json::Value,
    lend: &mut impl FnMut(&'a str) -> String,
) {
    use serde_json::Value::*;
    match work {
        Null => b.push(0),
        Bool(v) => b.push(1 + u8::from(*v)),
        Number(n) => {
            let (tag, bits) = if let Some(v) = n.as_u64() {
                (4, v)
            } else if let Some(v) = n.as_i64() {
                (3, v as u64)
            } else {
                (5, n.as_f64().unwrap().to_bits())
            };
            b.push(tag);
            b.extend_from_slice(&bits.to_le_bytes());
        }
        String(s) => string(b, 6, &lend(s)),
        Array(a) => {
            b.push(7);
            for v in a {
                pack_with(b, v, lend);
            }
            b.push(9);
        }
        Object(m) => {
            b.push(8);
            for (k, v) in m {
                string(b, 11, &lend(k));
                pack_with(b, v, lend);
            }
            b.push(10);
        }
    }
}
