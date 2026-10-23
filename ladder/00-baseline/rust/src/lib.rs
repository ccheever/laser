#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    String(String),
}

/// Appends the order-preserving encoding of a tuple to `out`.
pub fn encode(values: &[Value], out: &mut Vec<u8>) {
    for value in values {
        match value {
            Value::Null => out.push(0),
            Value::Bool(value) => out.extend_from_slice(&[1, u8::from(*value)]),
            Value::Int(value) => {
                out.push(2);
                out.extend_from_slice(&((*value as u64) ^ (1 << 63)).to_be_bytes());
            }
            Value::String(value) => {
                out.reserve(value.len() + 3);
                out.push(3);
                for chunk in value.as_bytes().split_inclusive(|&byte| byte == 0) {
                    out.extend_from_slice(chunk);
                    if chunk.last() == Some(&0) {
                        out.push(255);
                    }
                }
                out.extend_from_slice(&[0, 0]);
            }
        }
    }
}

/// Decodes a complete tuple, returning `None` if any value is malformed.
pub fn decode(mut input: &[u8]) -> Option<Vec<Value>> {
    let mut values = Vec::new();
    while let Some((&tag, rest)) = input.split_first() {
        input = rest;
        let value = match tag {
            0 => Value::Null,
            1 => {
                let (&byte, rest) = input.split_first()?;
                input = rest;
                Value::Bool(match byte {
                    0 => false,
                    1 => true,
                    _ => return None,
                })
            }
            2 => {
                let bytes = input.get(..8)?.try_into().ok()?;
                input = &input[8..];
                Value::Int((u64::from_be_bytes(bytes) ^ (1 << 63)) as i64)
            }
            3 => {
                let mut bytes = Vec::new();
                loop {
                    let end = input.iter().position(|&byte| byte == 0)?;
                    let escape = *input.get(end + 1)?;
                    bytes.extend_from_slice(&input[..end]);
                    input = &input[end + 2..];
                    match escape {
                        0 => break,
                        255 => bytes.push(0),
                        _ => return None,
                    }
                }
                Value::String(String::from_utf8(bytes).ok()?)
            }
            _ => return None,
        };
        values.push(value);
    }
    Some(values)
}

#[cfg(test)]
mod tests {
    use super::{decode, encode, Value};
    use Value::{Bool, Int, Null, String as Text};

    fn encoded(values: &[Value]) -> Vec<u8> {
        let mut bytes = Vec::new();
        encode(values, &mut bytes);
        bytes
    }

    fn examples() -> Vec<(Vec<Value>, Vec<u8>)> {
        vec![
            (vec![Null], vec![0]),
            (vec![Bool(false)], vec![1, 0]),
            (vec![Bool(true)], vec![1, 1]),
            (vec![Int(i64::MIN)], vec![2, 0, 0, 0, 0, 0, 0, 0, 0]),
            (
                vec![Int(-1)],
                vec![2, 127, 255, 255, 255, 255, 255, 255, 255],
            ),
            (vec![Int(0)], vec![2, 128, 0, 0, 0, 0, 0, 0, 0]),
            (vec![Int(1)], vec![2, 128, 0, 0, 0, 0, 0, 0, 1]),
            (
                vec![Int(i64::MAX)],
                vec![2, 255, 255, 255, 255, 255, 255, 255, 255],
            ),
            (vec![Text("".into())], vec![3, 0, 0]),
            (vec![Text("\0".into())], vec![3, 0, 255, 0, 0]),
            (vec![Text("a".into())], vec![3, 97, 0, 0]),
            (vec![Text("a\0".into())], vec![3, 97, 0, 255, 0, 0]),
            (vec![Text("aa".into())], vec![3, 97, 97, 0, 0]),
            (vec![Text("λ".into())], vec![3, 206, 187, 0, 0]),
            (vec![Text("a".into()), Null], vec![3, 97, 0, 0, 0]),
        ]
    }

    fn domain() -> Vec<Value> {
        vec![
            Null,
            Bool(false),
            Bool(true),
            Int(i64::MIN),
            Int(i64::MIN + 1),
            Int(-256),
            Int(-1),
            Int(0),
            Int(1),
            Int(255),
            Int(i64::MAX - 1),
            Int(i64::MAX),
            Text("".into()),
            Text("\0".into()),
            Text("\0\0".into()),
            Text("\0a".into()),
            Text("a".into()),
            Text("a\0".into()),
            Text("aa".into()),
            Text("aλ".into()),
            Text("λ".into()),
            Text("🦀".into()),
            Text("\u{10ffff}".into()),
        ]
    }

    #[test]
    fn worked_examples_byte_for_byte() {
        for (values, bytes) in examples() {
            assert_eq!(encoded(&values), bytes, "{values:?}");
            assert_eq!(decode(&bytes), Some(values));
        }
    }

    #[test]
    fn empty_tuple_and_append_semantics() {
        assert_eq!(decode(&[]), Some(vec![]));
        assert!(encoded(&[]).is_empty());
        let mut bytes = vec![255, 42];
        encode(&[], &mut bytes);
        assert_eq!(bytes, [255, 42]);
        encode(&[Int(-1)], &mut bytes);
        encode(&[Text("a\0λ".into()), Null], &mut bytes);
        assert_eq!(&bytes[..2], &[255, 42]);
        assert_eq!(
            decode(&bytes[2..]),
            Some(vec![Int(-1), Text("a\0λ".into()), Null])
        );
    }

    #[test]
    fn round_trips_and_tuple_ordering() {
        let values = domain();
        let mut keys = vec![vec![]];
        for first in &values {
            keys.push(vec![first.clone()]);
            for second in &values {
                keys.push(vec![first.clone(), second.clone()]);
            }
        }
        keys.sort();
        let encodings: Vec<_> = keys.iter().map(|key| encoded(key)).collect();
        for (key, bytes) in keys.iter().zip(&encodings) {
            assert_eq!(decode(bytes).as_ref(), Some(key));
        }
        for pair in encodings.windows(2) {
            assert!(pair[0] < pair[1], "{pair:?}");
        }
    }

    #[test]
    fn tuple_extensions_have_strict_encoding_prefixes() {
        let mut key = Vec::new();
        let mut previous = encoded(&key);
        for value in domain() {
            key.push(value);
            let bytes = encoded(&key);
            assert!(bytes.starts_with(&previous));
            assert!(bytes.len() > previous.len());
            assert_eq!(decode(&bytes), Some(key.clone()));
            previous = bytes;
        }
    }

    #[test]
    fn specified_malformed_inputs() {
        for bytes in [
            vec![4],
            vec![1],
            vec![1, 2],
            vec![2, 0],
            vec![3, 97],
            vec![3, 0],
            vec![3, 0, 1],
            vec![3, 255, 0, 0],
        ] {
            assert_eq!(decode(&bytes), None, "{bytes:?}");
            let mut with_valid_prefix = encoded(&[Null, Int(123), Text("ok".into())]);
            with_valid_prefix.extend_from_slice(&bytes);
            assert_eq!(decode(&with_valid_prefix), None);
        }
    }

    #[test]
    fn invalid_tags_boolean_payloads_and_string_escapes() {
        for byte in 0..=255 {
            if byte >= 4 {
                assert_eq!(decode(&[byte]), None);
            }
            if byte > 1 {
                assert_eq!(decode(&[1, byte]), None);
            }
            if byte != 0 && byte != 255 {
                assert_eq!(decode(&[3, 0, byte, 0, 0]), None);
            }
        }
    }

    #[test]
    fn truncated_payloads() {
        for count in 0..8 {
            let mut bytes = vec![2];
            bytes.extend(std::iter::repeat(0).take(count));
            assert_eq!(decode(&bytes), None);
        }
        let bytes = encoded(&[Text("a\0λ\0".into())]);
        for end in 1..bytes.len() {
            assert_eq!(decode(&bytes[..end]), None, "end={end}");
        }
    }

    #[test]
    fn invalid_utf8_is_rejected() {
        for payload in [
            vec![0x80],
            vec![0xc0, 0x80],
            vec![0xc2],
            vec![0xed, 0xa0, 0x80],
            vec![0xf4, 0x90, 0x80, 0x80],
            vec![0xff],
        ] {
            let mut bytes = vec![3];
            bytes.extend_from_slice(&payload);
            bytes.extend_from_slice(&[0, 0]);
            assert_eq!(decode(&bytes), None, "{payload:?}");
        }
    }

    #[test]
    fn varied_integers_and_long_strings_round_trip() {
        let mut state = 0x1234_5678_9abc_def0_u64;
        let mut values = Vec::new();
        for _ in 0..2048 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            values.push(Int(state as i64));
        }
        values.push(Text("a\0λ🦀\0".repeat(4096)));
        assert_eq!(decode(&encoded(&values)), Some(values));
    }
}
