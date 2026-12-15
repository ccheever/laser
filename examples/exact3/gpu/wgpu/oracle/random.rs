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
    let mut samples = 0;
    let mut formatted = 0;
    let mut out = [0u8; 4096];
    let mut message = String::new();
    for i in 0..1_000_000 {
        samples += 1;
        if i % 37 == 0 {
            text.clear();
            text.push_str(&"µ".repeat(161));
        } else {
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
        assert_eq!(
            actual, expected,
            "position sample {i} {bytes:?} {offset} {length} {row} {col}"
        );
        accepted += usize::from(expected != 0);
        let at = wgpu::SourceLocation {
            offset,
            length,
            line_number,
            line_position,
        };
        let origin = match next() % 4 {
            0 => None,
            1 => Some(("x'\n", 0)),
            2 => Some(("\u{301}é", 1)),
            _ => Some(("", 2)),
        };
        let (name, prelude) = origin.unwrap_or(("", 0));
        message.clear();
        let parts = [
            "",
            " ",
            "\t",
            "\n",
            "\r\n",
            "\r",
            "= ",
            " = note",
            "\u{2002}",
            "Shader '' parsing ",
            "Shader '' Parsing ",
            "🦊",
            "\0",
            "bad",
        ];
        if i % 4 == 0 {
            message.push_str(parts[9]);
        }
        for _ in 0..next() % 10 {
            message.push_str(parts[next() as usize % parts.len()]);
        }
        if i % 3 == 0 {
            message.push_str(&text);
        }
        let mut wire = message.as_bytes().to_vec();
        if i % 11 == 0 {
            wire.push(0xff);
        }
        let trimmed = message.trim();
        let first = message.len() - message.trim_start().len();
        let span = if trimmed.is_empty() || i % 11 == 0 {
            0
        } else {
            (first as u64) << 32 | (first + trimmed.len()) as u64
        };
        assert_eq!(
            crate::k::wg_error_span(&wire, true).unwrap(),
            span,
            "span {i} {wire:?}"
        );
        let info = wgpu::CompilationInfo {
            messages: vec![wgpu::CompilationMessage {
                message: message.clone(),
                message_type: wgpu::CompilationMessageType::Error,
                location: Some(at),
            }],
        };
        let want = if i % 11 == 0 || i % 7 == 0 {
            None
        } else {
            diagnostic(i, &text, info, &|_| origin)
        };
        let n = crate::k::wg_diagnostic(
            i,
            &bytes,
            &wire,
            name.as_bytes(),
            origin.is_some(),
            prelude as u64,
            actual,
            &mut out,
        )
        .unwrap() as usize;
        assert_eq!(
            out.get(..n),
            Some(want.as_deref().unwrap_or("").as_bytes()),
            "diagnostic {i} {bytes:?} {wire:?} {origin:?} {actual}"
        );
        formatted += usize::from(want.is_some());
        let pitch = (next() % 13) as usize;
        let row = (next() % 12) as usize;
        let n = if pitch > 0 {
            bytes.len() / pitch * row
        } else {
            0
        } + usize::from(i % 13 == 0);
        let valid =
            pitch > 0 && row <= pitch && bytes.len() % pitch == 0 && n == bytes.len() / pitch * row;
        assert_eq!(
            crate::k::wg_unpad(&bytes, &mut out[..n], row as _, pitch as _).unwrap(),
            valid,
            "unpad {i} {bytes:?} {row} {pitch} {n}"
        );
        if valid {
            let want = bytes
                .chunks_exact(pitch)
                .flat_map(|s| s[..row].iter().copied())
                .collect::<Vec<_>>();
            assert_eq!(&out[..n], want, "unpad {i} {bytes:?} {row} {pitch}");
        }
        let n = bytes.len() + usize::from(i % 17 == 0);
        assert_eq!(
            crate::k::wg_copy(&bytes, &mut out[..n]).unwrap(),
            n == bytes.len(),
            "copy {i} {bytes:?} {n}"
        );
        if n == bytes.len() {
            assert_eq!(&out[..n], bytes, "copy {i}");
        }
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
        assert_eq!(want, got, "clock sample {i} {start} {end} {bits}");
        let mut pair = [0; 16];
        pair[..8].copy_from_slice(&start.to_le_bytes());
        pair[8..].copy_from_slice(&end.to_le_bytes());
        let mut ticks = [0];
        let got = crate::k::wg_timestamp(&pair, 0, bits, &mut ticks)
            .unwrap()
            .then_some(ticks[0]);
        assert_eq!(want, got, "timestamp {i} {pair:?} {bits}");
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
    println!("RANDOM {samples} {accepted} {quoted} {formatted}");
}
