#[test]
fn seeded_comparisons() {
    let mut state = 0x9823129abe14285fu64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut text = String::new();
    let mut accepted = 0;
    for i in 0..1_000_000 {
        text.clear();
        for _ in 0..next() % 16 {
            text.push(match next() % 5 {
                0 => '\n',
                1 => 'µ',
                2 => 'a',
                3 => '🦊',
                _ => char::from_u32((next() % 0x110000) as u32).unwrap_or('\u{fffd}'),
            });
        }
        let mut bytes = text.as_bytes().to_vec();
        if i % 7 == 0 {
            bytes.push(0xff);
        }
        let offset = (next() % (bytes.len() + 1) as u64) as u32;
        let length = match i % 5 {
            0 => 0,
            1 => u32::MAX,
            _ => (next() % 7) as u32,
        };
        let prefix = &bytes[..offset as usize];
        let row = 1 + prefix.iter().filter(|&&x| x == 10).count() as u32;
        let col = 1 + prefix.iter().rev().take_while(|&&x| x != 10).count() as u32;
        let line_number = row + u32::from(i % 13 == 0);
        let line_position = col + u32::from(i % 17 == 0);
        let expected = std::str::from_utf8(&bytes)
            .ok()
            .and_then(|s| {
                position(
                    s,
                    wgpu::SourceLocation {
                        offset,
                        length,
                        line_number,
                        line_position,
                    },
                )
            })
            .map_or(0, |(l, c)| ((l as u64) << 32) | c as u64);
        let actual =
            crate::k::wg_position(&bytes, offset, length, line_number, line_position).unwrap();
        assert_eq!(actual, expected, "position sample {i}");
        accepted += usize::from(expected != 0);
        let start = next();
        let end = next();
        let bits = match i % 3 {
            0 => next() as u32,
            1 => 0x3f800000,
            _ => 0x3d000000 | (next() as u32 & 0x03ffffff),
        };
        let want = ticks_to_nanos(start, end, f32::from_bits(bits));
        let got = (crate::k::wg_ticks(start, end, bits, true).unwrap() != 0)
            .then(|| crate::k::wg_ticks(start, end, bits, false).unwrap());
        assert_eq!(want, got, "clock sample {i}");
    }
    let mut quoted = 0;
    let mut dst = [0u8; 16];
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        for standalone in [false, true] {
            let input = if standalone {
                c.to_string()
            } else {
                format!("a{c}")
            };
            let want = input.escape_debug().to_string();
            let n = crate::k::wg_quote(input.as_bytes(), standalone, &mut dst).unwrap() as usize;
            assert_eq!(
                &dst[..n],
                want.as_bytes(),
                "scalar {c:?} standalone {standalone}"
            );
            quoted += 1;
        }
    }
    println!("RANDOM 1000000 {accepted} {quoted}");
}
