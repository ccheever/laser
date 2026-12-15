#[cfg(test)]
pub(crate) fn collect() {
    let mut cases = vec![
        (0, 0, f32::INFINITY),
        (100, 100, 1.0),
        (0, u64::MAX, 1.0),
        (100, 200, 41.666668),
        (200, 100, 1.0),
        (0, 1 << 63, 2.0),
        (0, u64::MAX, 2.0),
        (0, 1, 0.5),
        (0, 1, 0.49999997),
        (0, 1, 1.5),
        (0, 1, 0.0),
        (0, 1, -0.0),
        (0, 1, f32::from_bits(1)),
        (0, 1, f32::MAX),
        (0, 1 << 62, 2.0),
        (0, 1 << 62, 2.5),
        (0, u64::MAX, 0.5),
        (0, u64::MAX, 0.99999994),
        (4934327748291, 0, 1.0),
    ];
    for p in [0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        cases.push((10, 20, p));
    }
    let mut r = 53674563u64;
    for _ in 0..100 {
        r = r.wrapping_mul(6364136223846793005).wrapping_add(1);
        cases.push((
            r >> 17,
            r,
            f32::from_bits(0x3e000000 | ((r as u32) & 0x01ffffff)),
        ));
    }
    for (start, end, period) in cases {
        let n = ticks_to_nanos(start, end, period);
        let bits = period.to_bits();
        for presence in [true, false] {
            let expected = if presence {
                n.is_some() as u64
            } else {
                n.unwrap_or(0)
            };
            println!(
                "VECTOR wg_ticks(start: {start}, end: {end}, bits: {bits}, presence: {presence})=={expected}"
            );
        }
    }
    for text in ["é", "a\n水x", "", "a\r\n", "ß🦊é"] {
        let source: String = text.bytes().map(|x| format!("\\x{x:02x}")).collect();
        for offset in 0..=text.len() as u32 + 1 {
            for length in [0, 1, 2, 3, 4, u32::MAX] {
                let prefix = &text.as_bytes()[..(offset as usize).min(text.len())];
                let line = 1 + prefix.iter().filter(|&&x| x == 10).count() as u32;
                let column = 1 + prefix.iter().rev().take_while(|&&x| x != 10).count() as u32;
                for (line, column) in [(line, column), (0, column), (line, column + 1)] {
                    let r = position(
                        text,
                        wgpu::SourceLocation {
                            offset,
                            length,
                            line_number: line,
                            line_position: column,
                        },
                    );
                    let answer = r.map_or(0, |(l, c)| ((l as u64) << 32) | c as u64);
                    println!(
                        "VECTOR wg_position(source: b\"{source}\", offset: {offset}, length: {length}, line: {line}, column: {column})=={answer}"
                    );
                }
            }
        }
    }
    for f in [
        Format::Rgba8Unorm,
        Format::R8Unorm,
        Format::Rgba16Float,
        Format::Astc4x4Unorm,
        Format::Astc8x8Unorm,
        Format::Bc7RgbaUnorm,
    ] {
        let fmt = f as u32;
        for width in [
            0u32, 1, 3, 4, 7, 8, 9, 31, 32, 33, 63, 64, 65, 255, 256, 257,
        ] {
            let height = 9;
            println!(
                "VECTOR wg_pitch(width: {width}, fmt: {fmt})=={}",
                (u64::from(width) * u64::from(f.bytes_per_pixel())).div_ceil(256) * 256
            );
            println!(
                "VECTOR wg_extent(fmt: {fmt}, n: {width})=={}",
                width.next_multiple_of(f.block_size().0)
            );
            println!(
                "VECTOR wg_texture_bytes(fmt: {fmt}, width: {width}, height: {height})=={}",
                f.row_bytes(width) * u64::from(f.block_rows(height))
            );
        }
    }
}

#[cfg(test)]
pub(crate) fn messages() {
    let bytes = |s: &str| s.bytes().map(|x| format!("\\x{x:02x}")).collect::<String>();
    for s in [
        "",
        " \r\n",
        "a",
        "a\n",
        "é",
        "🌐\r\n \r\n水é",
        "a\0\t'\"\\\u{7f}\u{1b}\u{301}\u{200b}",
        "\u{80}\u{a0}\u{10ffff}",
    ] {
        for standalone in [true, false] {
            let expected = if standalone {
                s.chars().flat_map(char::escape_debug).collect()
            } else {
                s.escape_debug().to_string()
            };
            println!(
                "VECTOR wg_check_quote(text: b\"{}\", standalone: {standalone}, expected: b\"{}\")",
                bytes(s),
                bytes(&expected)
            );
        }
    }
    for msg in [
        "",
        " \t\n",
        "bad type",
        "Shader '' parsING syntax error\n  = kept",
        "  Shader '' parsing syntax error\r\n  2 │ x\n  = first  \n   = note\n",
        "\u{2002}a\r\n\t= é\n= 3 \n",
        "x\n= \nz\n=\n   x",
        "Shader '' parsing ",
    ] {
        let want = msg.trim();
        let first = msg.len() - msg.trim_start().len();
        let answer = if want.is_empty() {
            0
        } else {
            ((first as u64) << 32) | (first + want.len()) as u64
        };
        println!(
            "VECTOR wg_error_span(message: b\"{}\", error: true)=={answer}",
            bytes(msg)
        );
        if want.is_empty() {
            continue;
        }
        let long = format!(
            "generated\r\n{}let cast = true;\t// \x1b{}\r\nnext",
            "水".repeat(200),
            "z".repeat(200)
        );
        for (source, offset) in [
            ("é", 0),
            ("  \r\nok", 0),
            ("é", 1),
            ("name\n", 5),
            ("a\nb", 2),
            ("a\r", 0),
            ("a\r\nb", 0),
            ("a\rb", 0),
            ("a\nb", 0),
            (long.as_str(), long.find("cast").unwrap()),
        ] {
            let prefix = &source.as_bytes()[..offset];
            let at = wgpu::SourceLocation {
                offset: offset as u32,
                length: 0,
                line_number: 1 + prefix.iter().filter(|&&x| x == 10).count() as u32,
                line_position: 1 + prefix.iter().rev().take_while(|&&x| x != 10).count() as u32,
            };
            let location = position(source, at).map_or(0, |(l, c)| ((l as u64) << 32) | c as u64);
            for origin in [
                None,
                Some(("rain", 0)),
                Some(("ü'\n", 1)),
                Some(("rain", 2)),
            ] {
                let info = wgpu::CompilationInfo {
                    messages: vec![wgpu::CompilationMessage {
                        message: msg.into(),
                        message_type: wgpu::CompilationMessageType::Error,
                        location: Some(at),
                    }],
                };
                let expected = diagnostic(4, source, info, &|_| origin).unwrap();
                let (name, prelude) = origin.unwrap_or(("", 0));
                println!(
                    "VECTOR wg_check_diagnostic(source: b\"{}\", message: b\"{}\", name: b\"{}\", named: {}, prelude: {prelude}, location: {location}, expected: b\"{}\")",
                    bytes(source),
                    bytes(msg),
                    bytes(name),
                    origin.is_some(),
                    bytes(&expected)
                );
            }
        }
    }
}
