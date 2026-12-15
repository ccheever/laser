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

pub fn pending_cases() {
    struct R(u32);
    impl GlyphRasterizer for R {
        fn rasterize(&mut self, _: u32, gid: u16, _: u32) -> Option<GlyphBitmap> {
            self.0 += 1;
            if gid == 0 {
                return None;
            }
            Some(GlyphBitmap {
                width: 2,
                height: 1,
                bearing_x: 0,
                bearing_y: 0,
                format: if gid % 2 == 0 {
                    GlyphFormat::Alpha8
                } else {
                    GlyphFormat::Rgba8
                },
                pixels: vec![gid as u8; 7],
            })
        }
    }
    for ids in [
        &[1u16, 2, 1, 2][..],
        &[0, 2, 4, 0, 3],
        &[1, 3, 5, 7, 9],
        &[2, 2, 2],
        &[1, 2, 3, 4],
    ] {
        for clear in [true, false] {
            let mut r = R(0);
            let mut cache = GlyphAtlasCache::new(32);
            let mut hits = vec![];
            for &gid in ids {
                let key = GlyphKey {
                    face_index: 0,
                    gid,
                    size_bits: 10f32.to_bits(),
                };
                let before = r.0;
                let a = cache.alpha.entries.contains_key(&key);
                let b = cache.color.entries.contains_key(&key);
                let result = cache.insert_with(key, &mut r, 1, &[]);
                hits.extend([
                    a as u8,
                    b as u8,
                    if r.0 > before {
                        2
                    } else {
                        result.unwrap().format as u8
                    },
                ]);
            }
            let mut rows = vec![];
            let mut bytes = vec![];
            for u in &cache.pending_uploads {
                rows.extend([
                    u.format as u8,
                    u.x as u8,
                    u.y as u8,
                    u.width as u8,
                    u.height as u8,
                    bytes.len() as u8,
                    u.bytes.len() as u8,
                ]);
                bytes.extend_from_slice(&u.bytes)
            }
            if clear {
                cache.clear()
            }
            let n = cache.take_uploads().len();
            assert!(cache.take_uploads().is_empty());
            let hex = |v: &[u8]| v.iter().map(|x| format!("{x:02x}")).collect::<String>();
            println!(
                "pending {clear} {n} {} {} {}",
                hex(&hits),
                hex(&rows),
                hex(&bytes)
            );
        }
    }
}
