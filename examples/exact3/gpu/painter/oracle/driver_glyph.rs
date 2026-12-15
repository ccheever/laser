pub fn shade_cases() {
    // Compare the clipped RGBA sampler even for partial bitmap rows.
    for size in [0, 1, 7, 16] {
        let bytes: Vec<u8> = (0..size).map(|i| (19 * i) as u8).collect();
        let pixels = if bytes.is_empty() {
            "-".to_owned()
        } else {
            bytes.iter().map(|b| format!("{b:02x}")).collect()
        };
        let shade = ClippedColorGlyph {
            origin_x: -1,
            origin_y: 1,
            width: 2,
            alpha: 0.625,
            bitmap: Arc::new(GlyphBitmap {
                width: 2,
                height: 2,
                bearing_x: 0,
                bearing_y: 0,
                format: GlyphFormat::Rgba8,
                pixels: bytes,
            }),
        };
        for y in 1..=2 {
            let answer = crate::Shade::sample(&shade, 0, y);
            let dst: String = answer
                .iter()
                .flat_map(|x| x.to_le_bytes())
                .map(|b| format!("{b:02x}"))
                .collect();
            println!("shade {y} {pixels} {dst}");
        }
    }
}
