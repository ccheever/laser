// Exercise the exact Data reader used by FrameData. Numeric test labels
// describe the typed Rust error. The input follows the expected result.
fn payload_vectors() {
    use exact_game_core::InputEvent;
    use exact_game_data::{Data, DecodeError, Reader};
    fn sample(bytes: &[u8]) {
        let mut r = Reader::new(bytes);
        let decoded = r
            .u64()
            .and_then(|_| Vec::<InputEvent>::decode(&mut r))
            .and_then(|v| r.finish().map(|_| v));
        let (code, at, ty, tag) = match decoded {
            Ok(_) => (0u32, bytes.len(), 0u64, 0u32),
            Err(DecodeError::End { at }) => (1, at, 0, 0),
            Err(DecodeError::Invalid { at, what }) => (
                match what {
                    "a length within the bytes" => 2,
                    "UTF-8" => 3,
                    "a bool" => 4,
                    "the end of the value" => 8,
                    "a count within the bytes" => 9,
                    _ => panic!("{what}"),
                },
                at,
                0,
                0,
            ),
            Err(DecodeError::UnknownVariant { ty, tag }) => {
                if ty == 230576590181802929 {
                    (6, 45, ty, tag)
                } else {
                    (7, 21, ty, tag)
                }
            }
            Err(other) => panic!("{other:?}"),
        };
        let mut result = code.to_le_bytes().to_vec();
        result.extend(u32::try_from(at).unwrap().to_le_bytes());
        result.extend(ty.to_le_bytes());
        result.extend(tag.to_le_bytes());
        result.extend(bytes);
        vector("payload", &result);
    }
    let mut empty = vec![0; 12];
    sample(&empty);
    empty[8] = 1;
    sample(&empty);
    for tag in 0u32..=7 {
        let mut raw = empty.clone();
        raw.extend(77u64.to_le_bytes());
        raw.push(9);
        raw.extend(tag.to_le_bytes());
        if tag <= 2 || tag == 5 {
            raw.extend([2, 0, 0, 0, b'x', b'y']);
        }
        if tag == 2 {
            raw.extend(17u32.to_le_bytes());
            raw.extend(18u32.to_le_bytes());
        }
        if tag == 4 || tag == 5 {
            raw.extend([1, 0, 0, 0, 55]);
        }
        if tag == 6 {
            raw.extend(31u64.to_le_bytes());
            raw.extend(32u64.to_le_bytes());
        }
        if tag == 3 {
            for v in [11u32, 12, 13, 14, 15, 2] {
                raw.extend(v.to_le_bytes());
            }
            raw.push(0);
            sample(&raw);
            raw[49] = 2;
            sample(&raw);
            raw[49] = 1;
            for v in 21u32..27 {
                raw.extend(v.to_le_bytes());
            }
            raw[45] = 4;
            sample(&raw);
            raw[45] = 2;
        }
        sample(&raw);
        sample(&raw[..raw.len() - 1]);
        if tag == 0 || tag == 5 {
            raw[29] = 255;
            sample(&raw);
        }
    }
    let mut many = empty;
    many[8] = 3;
    for _ in 0..3 {
        many.extend(77u64.to_le_bytes());
        many.extend([9, 0, 0, 0, 0, 2, 0, 0, 0, b'x', b'y']);
    }
    sample(&many);
    many.push(0);
    sample(&many);
}
