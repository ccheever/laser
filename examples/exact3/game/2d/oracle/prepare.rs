fn set_cases() {
    let mut sets: Vec<_> = invalid_sets().into_iter().map(|(s, _)| s).collect();
    for mode in 0..23 {
        let mut s = custom_set();
        s.glyphs.reverse();
        match mode {
            0 => s.rgba.clear(),
            1 => s.line_height = 0.,
            2 => s.baseline = f32::NAN,
            3 => s.glyphs[1].cell[1] = u32::MAX,
            4 => s.glyphs[1].advance = -1.,
            5 => s.glyphs[2].offset.x = f32::NAN,
            6 => s.glyphs[0].offset.y = f32::INFINITY,
            7 => s.kerning[0].1 = f32::NAN,
            8 => s.kerning.push(s.kerning[0]),
            9 => s.kerning.push((('A', 'B'), 0.)),
            10 => s.kerning.push((('0', 'B'), 0.)),
            11 => s.replacement = '~',
            12 => s.glyphs[0].advance = -0.,
            14 => s.replacement = 'V',
            16..=22 => {
                // Fail at progressively later stages while preserving all later faults.
                if mode<=16 {s.rgba.clear();}
                if mode<=17 {s.line_height=0.;}
                if mode<=18 {s.glyphs[1].character=s.glyphs[0].character;}
                if mode<=19 {s.glyphs[0].cell[2]=0;}
                if mode<=20 {s.glyphs[0].advance=-1.;}
                if mode<=21 {s.glyphs[0].offset.x=f32::NAN;}
                s.kerning[0].1=f32::NAN;
                s.replacement='~';
            }
            13 => s.kerning.push((('V', 'A'), 0.)),
            _ => (),
        }
        sets.push(s);
    }
    let rows = |g: &Glyph| {
        [
            g.character as u32,
            g.cell[0],
            g.cell[1],
            g.cell[2],
            g.cell[3],
            g.advance.to_bits(),
            g.offset.x.to_bits(),
            g.offset.y.to_bits(),
        ]
    };
    for set in sets {
        let mut w = vec![
            set.image_size[0],
            set.image_size[1],
            set.rgba.len() as u32,
            set.line_height.to_bits(),
            set.baseline.to_bits(),
            set.replacement as u32,
            set.glyphs.len() as u32,
            set.kerning.len() as u32,
        ];
        w.extend(set.glyphs.iter().flat_map(rows));
        for &((a, b), v) in &set.kerning {
            w.extend([a as u32, b as u32, v.to_bits()]);
        }
        match std::panic::catch_unwind(|| text::prepare(&[set])) {
            Err(err) => {
                let msg = err.downcast_ref::<String>().unwrap();
                let code = [
                    ("RGBA image", 284),
                    ("line height", 285),
                    ("appears twice", 286),
                    ("inside the glyph", 287),
                    ("advance", 288),
                    ("offset", 289),
                    ("kerning", 290),
                    ("replacement", 291),
                ]
                .into_iter()
                .find(|(key, _)| msg.contains(key))
                .unwrap()
                .1;
                let c = msg
                    .split("character code ")
                    .nth(1)
                    .map_or(0, |s| s.split_whitespace().next().unwrap().parse().unwrap());
                w.extend([code, c]);
            }
            Ok(p) => {
                w.extend([0, p.sets[0].replacement as u32]);
                w.extend(p.sets[0].glyphs.iter().flat_map(rows));
            }
        }
        row("validate", &w);
    }
    for dims in [
        vec![],
        vec![(1, 1, 1)],
        vec![(1, 1, 8192)],
        vec![(1, 8192, 1), (2, 1, 1)],
        vec![(1, 8191, 1), (2, 1, 1)],
        vec![(1, 1, 8192), (2, 8192, 1)],
        vec![(1, 8193, 1)],
        vec![(1, 1, 8193)],
        vec![(3, 2, 2), (3, 4, 3)],
        vec![(3, 8193, 1), (3, 1, 1)],
        vec![(1, 2, 4), (2, 3, 2), (3, 1, 3)],
    ] {
        let mut inputs = vec![];
        let mut w = vec![dims.len() as u32];
        for (id, x, y) in dims {
            w.extend([id, x, y]);
            inputs.push(GlyphSet::new(
                GlyphSetId::new(id as u16),
                [x, y],
                vec![id as u8; (x * y * 4) as usize],
                2.,
                1.,
                'A',
                vec![Glyph::new('A', [0, 0, 1, 1], 1., Vec2::ZERO)],
            ));
        }
        match std::panic::catch_unwind(|| text::prepare(&inputs)) {
            Ok(p) => {
                w.extend([0, p.size[0], p.size[1]]);
                for set in p.sets {
                    w.extend(&set.glyphs[0].cell[..2]);
                }
                if p.rgba.len() <= 128 {
                    w.extend(
                        p.rgba
                            .chunks_exact(4)
                            .map(|b| u32::from_le_bytes(b.try_into().unwrap())),
                    );
                }
            }
            Err(e) => {
                let m = e.downcast_ref::<String>().unwrap();
                w.push(if m.contains("registered twice") {
                    292
                } else if m.contains("combined") {
                    298
                } else if m.contains("device") {
                    297
                } else {
                    panic!()
                });
            }
        }
        row("setpack", &w);
    }
}
