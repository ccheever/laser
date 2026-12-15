use exact_core::{
    layout_seam::*,
    style_ir::{ComputedStyle, TypographyRows},
};
pub fn collect() {
    let mut bytes = Vec::new();
    for s in [
        "",
        " \t\r\n",
        "abc ",
        " hello   world\n\n",
        "a\u{a0}b",
        "🕊\t中\r  æ",
        " \u{2003}a\u{3000} ",
    ] {
        for at in (0..=s.len()).filter(|&i| s.is_char_boundary(i)) {
            let mut c = Collapsed::default();
            c.push(&s[..at]);
            bytes.extend([s.len() as u8, at as u8, c.length() as u8]);
            c.push(&s[at..]);
            bytes.push(c.length() as u8);
            bytes.extend(s.as_bytes());
        }
    }
    std::fs::write("collapsed.bin", bytes).unwrap();
    let mut data = Vec::new();
    let mut style = ComputedStyle::default();
    for font in [0, 1, 7, 769, 2147483647] {
        style.font_size = font;
        let size = font_size(LayoutKind::Text, &style);
        for whitespace in 0..5 {
            for spacing in [-9.9f32, 0., 0.005, 0.5, 2., f32::MAX, f32::NAN] {
                for (length, count, width, clamp) in [
                    (0, 1, 0, 0),
                    (7, 3, 2000, 0),
                    (17, 6, 2320, 3),
                    (1, usize::MAX, 3000, 0),
                    (usize::MAX, 3, i32::MAX, 1),
                ] {
                    let t = TypographyRows {
                        whitespace,
                        spacing: spacing.to_bits(),
                        clamp,
                        ..Default::default()
                    };
                    let m = Monospace::summarized(
                        &[(length, count)],
                        length,
                        MeasureFont {
                            size,
                            typography: Some(&t),
                            runs: None,
                        },
                        width,
                    );
                    data.extend([
                        font as u32,
                        whitespace as u32,
                        t.spacing,
                        length as u32,
                        (length >> 32) as u32,
                        count as u32,
                        (count >> 32) as u32,
                        width as u32,
                        clamp,
                    ]);
                    match m {
                        Ok(m) => {
                            data.extend([0, m.width as u32, m.height as u32, m.baseline as u32])
                        }
                        Err(e) => data.extend([super::error(e), 0, 0, 0]),
                    }
                }
            }
        }
    }
    std::fs::write(
        "lines.bin",
        data.into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
}
