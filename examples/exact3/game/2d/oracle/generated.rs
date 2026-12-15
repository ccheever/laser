// Linked only into the Rust oracle. Reuse the pinned prepare, Text,
// layout, glyph and report bodies. The K code sees only input bytes.
fn generated() {
    let sets = text::prepare(&[font::ascii_set(), custom_set()]);
    let tables: Vec<_> = sets
        .sets
        .iter()
        .map(|s| {
            let mut glyphs = Vec::new();
            for g in &s.glyphs {
                glyph_words(&mut glyphs, g);
            }
            let mut pairs = Vec::new();
            for &((x, y), k) in &s.kerning {
                pairs.extend([x as u32, y as u32, k.to_bits()]);
            }
            (glyphs, pairs)
        })
        .collect();
    let mut seed = 0x5722cc11;
    let mut buf = [0; 128];
    let mut dst = [0; 1543];
    let mut pixels = [0; 12288];
    let mut sample = Vec::new();
    let mut accepted = 0;
    let mut total = 0;
    for i in 0..1_048_576u32 {
        sample.clear();
        let align = [Alignment::Start, Alignment::Center, Alignment::End][i as usize % 3];
        let idx = (i as usize / 3) % 2;
        let set = &sets.sets[idx];
        let (glyphs, pairs) = &tables[idx];
        match i % 1024 {
            0..=3 => sample.resize((127 + i % 4) as usize, b'A'),
            4 => sample.resize(257, b'V'),
            5 => sample.resize(128, b'\n'),
            6 => sample.resize(255, b' '),
            7 => sample.push((i >> 10) as u8),
            _ => {
                let pieces = [
                    b"A".as_slice(),
                    b"AV",
                    b"\n",
                    b"\n\n",
                    b" ",
                    b"?",
                    b"\0",
                    b"\r",
                    b"\t",
                    b"\x7f",
                    "λ".as_bytes(),
                    "🚀".as_bytes(),
                    "\u{10ffff}".as_bytes(),
                    b"\x1f",
                    b"V",
                    b"9",
                ];
                let n = random(&mut seed) >> 28;
                for _ in 0..n {
                    sample.extend(pieces[(random(&mut seed) >> 28) as usize]);
                }
                if i % 31 == 0 {
                    sample.push((random(&mut seed) >> 24) as u8);
                }
            }
        }
        let bytes = &sample[..];
        let input = std::str::from_utf8(bytes);
        let expected = if bytes.len() > 128 {
            280
        } else if input.is_err() {
            1
        } else {
            0
        };
        let size = 7.25f32.to_bits();
        let gap = 1.5f32.to_bits();
        let a = align as u32;
        let inline = k::g2_inline(bytes, &mut buf).unwrap();
        let builtin = k::g2_builtin_layout(bytes, size, gap, a, 0, 0, &mut dst).unwrap();
        let n = k::g2_hud_layout(
            bytes,
            3.5f32.to_bits(),
            11f32.to_bits(),
            14f32.to_bits(),
            a,
            &mut pixels,
        )
        .unwrap();
        let layout = |dst: &mut [u32]| {
            k::g2_layout(crate::last_zero(),
                bytes,
                size,
                gap,
                a,
                set.line_height.to_bits(),
                set.baseline.to_bits(),
                set.replacement as u32,
                glyphs,
                pairs,
                dst,
            )
            .unwrap()
        };
        assert_eq!(
            (inline, builtin),
            (expected, expected),
            "case {i} {bytes:?}"
        );
        if let Ok(s) = input {
            let actual = hud::generated_layout(s, align);
            assert_eq!(n as usize, actual.len() / 48, "case {i} {bytes:?}");
            assert_eq!(&pixels[..actual.len()], actual, "case {i} {bytes:?}");
        } else {
            assert_eq!(n, u32::MAX, "case {i} {bytes:?}");
        }
        if expected == 0 {
            let value = Text::new(input.unwrap(), 7.25, [255; 4])
                .alignment(align)
                .line_gap(1.5);
            assert_eq!(
                value.string().as_bytes(),
                &buf[..bytes.len()],
                "case {i} {bytes:?}"
            );
            assert!(buf[bytes.len()..].iter().all(|&b| b == 0));
            for at in 0..=idx {
                let l = text::layout(&value.clone().set(sets.sets[at].id), &sets.sets);
                let mut words = l.rect.map(f32::to_bits).to_vec();
                words.extend([l.lines as u32, l.characters as u32, l.replaced as u32]);
                for g in &l.glyphs {
                    words.push(g.part);
                    glyph_words(&mut words, &g.glyph);
                    words.extend([g.at.x.to_bits(), g.at.y.to_bits(), g.replacement as u32]);
                }
                if at == 0 {
                    assert_eq!(&dst[..words.len()], words, "builtin {i} {bytes:?}");
                }
                if at == idx {
                    assert_eq!(layout(&mut dst), 0, "layout {i} {bytes:?}");
                    assert_eq!(&dst[..words.len()], words, "prepared {i} {bytes:?}");
                }
            }
            accepted += 1;
        } else {
            if let Ok(s) = input {
                assert!(std::panic::catch_unwind(|| Text::new(s, 7.25, [255; 4])).is_err());
            }
            assert_eq!(layout(&mut dst), expected, "case {i} {bytes:?}");
        }
        total += 1;
    }
    let reports = report::generated_reports();
    let mut reads = 0;
    for i in 0..4096 {
        let rgba: Vec<_> = (0..1024).map(|_| random(&mut seed).to_be_bytes()[0]).collect();
        let w = 1u32 << (i % 9);
        let h = 256 / w;
        let cols = 1u32 << (i / 9 % (w.trailing_zeros() + 1));
        let rows = 1u32 << (i / 81 % (h.trailing_zeros() + 1));
        let atlas = Atlas::new([w,h],[cols,rows],rgba.clone());
        for j in 0..256 {
            let cell = j % (cols * rows);
            let value = k::g2_colour(w,h,cols,rows,cell,&rgba).unwrap();
            assert_eq!(value, u64::from(u32::from_le_bytes(atlas.colour(cell))),
                       "atlas {i} cell {cell} grid {cols}x{rows} {rgba:?}");
            reads += 1;
        }
    }
    println!("{total} {accepted} {reports} {reads}");
}
