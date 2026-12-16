use exact_text_android as reference;
use ta_adapter as adapter;

fn next(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}
fn main() {
    let mut seed = 0xcafe1234;
    let mut maps = 0;
    let mut valid = 0;
    let mut invalid = 0;
    let mut a = reference::Utf16Map::default();
    let mut b = adapter::Utf16Map::default();
    let mut raw = Vec::new();
    let mut text = String::new();
    for i in 0..1_000_000 {
        text.clear();
        for _ in 0..(next(&mut seed) >> 28) {
            let value = next(&mut seed);
            text.push(match value % 8 {
                0 => '\0',
                1 => '\r',
                2 => '\n',
                3 => '\u{7ff}',
                4 => '\u{10000}',
                _ => char::from_u32(value % 0x110000).unwrap_or('\u{fffd}'),
            });
        }
        a.fill(&text);
        b.fill(&text);
        assert_eq!(a.unit_len(), b.unit_len(), "{text:?}");
        for j in 0..=text.len() + 1 {
            assert_eq!(a.unit(j), b.unit(j), "{text:?} {j}");
            assert_eq!(a.byte(j), b.byte(j), "{text:?} {j}");
        }
        maps += 1;
        raw.clear();
        let word = |buf: &mut Vec<u8>, v: u32| buf.extend(v.to_le_bytes());
        word(&mut raw, next(&mut seed));
        let faces = (next(&mut seed) >> 30) as u16;
        word(&mut raw, faces as u32);
        for j in 0..faces {
            let s = if j == 1 { "" } else { &text };
            raw.extend((s.len() as u16).to_le_bytes());
            raw.extend(s.as_bytes());
        }
        let n = next(&mut seed) >> 29;
        word(&mut raw, n);
        for j in 0..n {
            word(&mut raw, next(&mut seed));
            raw.extend(((j as u16) % faces.max(1)).to_le_bytes());
            for _ in 0..4 {
                word(&mut raw, next(&mut seed));
            }
        }
        let at = next(&mut seed) as usize % raw.len();
        match i % 8 {
            0 => raw.truncate(at),
            1 => raw[at] ^= 255,
            2 => raw.extend([0, 255, 12]),
            3 => raw[at] = next(&mut seed) as u8,
            4 => raw[4..8].copy_from_slice(&next(&mut seed).to_le_bytes()),
            5 if faces != 0 => raw[10] = 0xff,
            _ => (),
        }
        let r = reference::decode_packed_run(&raw);
        let k = adapter::decode_packed_run(&raw);
        match (r, k) {
            (None, None) => invalid += 1,
            (Some(a), Some(b)) => {
                valid += 1;
                assert_eq!(
                    (a.total_advance.to_bits(), a.glyphs.len()),
                    (b.total_advance.to_bits(), b.glyphs.len()),
                    "{raw:?}"
                );
                for (x, y) in a.glyphs.iter().zip(&b.glyphs) {
                    assert_eq!(
                        (
                            x.id,
                            &x.face_key,
                            x.advance.to_bits(),
                            x.x_offset.to_bits(),
                            x.y_offset.to_bits(),
                            x.utf16_index
                        ),
                        (
                            y.id,
                            &y.face_key,
                            y.advance.to_bits(),
                            y.x_offset.to_bits(),
                            y.y_offset.to_bits(),
                            y.utf16_index
                        ),
                        "{raw:?}"
                    );
                }
            }
            _ => panic!("case {i}: {raw:?}"),
        }
    }
    println!("{maps} {valid} {invalid} {}", longest_face());
}

// A single packed face can occupy the entire u16 span. Test all lead
// bytes in that final byte and repeat with a truncated glyph record too.
fn longest_face() -> usize {
    let mut raw = vec![0; 4];
    raw.extend(1u32.to_le_bytes());
    raw.extend(u16::MAX.to_le_bytes());
    raw.extend(std::iter::repeat_n(b'x', usize::from(u16::MAX)));
    let last = raw.len() - 1;
    raw.extend(1u32.to_le_bytes());
    raw.extend([0; 22]);
    let mut cases = 0;
    for b in 0..=255u8 {
        raw[last] = b;
        for n in [raw.len() - 1, raw.len()] {
            let rust = reference::decode_packed_run(&raw[..n]);
            let port = adapter::decode_packed_run(&raw[..n]);
            assert_eq!(
                rust, port,
                "maximum name, final byte {b}, buffer length {n}"
            );
            cases += 1;
        }
    }
    cases
}
