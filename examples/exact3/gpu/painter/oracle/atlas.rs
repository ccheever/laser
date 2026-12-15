pub fn atlas_cases() {
    for dim in [1, 16, 64, 100, 256] {
        let mut a = GlyphAtlasCache::new(dim);
        let mut words = vec![dim as u64];
        let mut seed = 12345678u32;
        for i in 0..52 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut submission = i as u64 / 3 + 1;
            let mut flight = if i % 3 == 0 { submission - 1 } else { 0 };
            let (mut gid, w, h) = match i {
                0..=2 => (if i == 1 { 2 } else { 1 }, 28, 28),
                3 | 4 => (3, 28, 28),
                5 => (4, 0, 1),
                6 => (4, 5, 50),
                7 => (5, 12, 100),
                8 => (6, 14, 129),
                18..=20 => ((i - 17) as u16, 62, 16),
                21 => (2, 62, 16),
                22 => (4, 62, 16),
                _ => (
                    (seed % 12) as u16,
                    1 + (seed >> 8) % 63,
                    1 + (seed >> 16) % 66,
                ),
            };
            if i == 4 {
                a.rebind_submission(1, 99);
            }
            if i == 5 {
                flight = 99;
            }
            if i == 6 {
                submission = 100;
            }
            if i == 18 {
                a.clear();
                gid = 11;
            }
            let key = GlyphKey {
                face_index: 0,
                gid,
                size_bits: 16f32.to_bits(),
            };
            let bmp = GlyphBitmap {
                width: w,
                height: h,
                bearing_x: -1,
                bearing_y: 20,
                format: GlyphFormat::Alpha8,
                pixels: vec![0; 5],
            };
            let planned = a.planned_upload_bytes(key, &bmp);
            let outcome = a.place(key, &bmp, submission, &[flight]);
            let (code, x, y, upload) = match outcome {
                CacheOutcome::Busy => (1, 0, 0, 0),
                CacheOutcome::TooLarge => (2, 0, 0, 0),
                CacheOutcome::Hit {
                    cached: c,
                    upload_bytes,
                } => (0, c.atlas_x, c.atlas_y, upload_bytes),
            };
            let uploads = a.take_uploads();
            words.extend([
                gid as u64,
                w as u64,
                h as u64,
                submission,
                flight,
                planned as u64,
                code,
                x as u64,
                y as u64,
                upload as u64,
                uploads.len() as u64,
                a.cached_count() as u64,
                a.alpha.use_clock,
                a.alpha.next_y as u64,
                a.alpha.shelves.len() as u64,
            ]);
            for k in 1..=12 {
                let key = GlyphKey { gid: k, ..key };
                words.push(
                    a.alpha
                        .entries
                        .get(&key)
                        .map_or(0, |c| c.atlas_x as u64 | ((c.atlas_y as u64) << 32)),
                );
            }
        }
        println!(
            "bank {}",
            words
                .iter()
                .flat_map(|x| x.to_le_bytes())
                .map(|x| format!("{x:02x}"))
                .collect::<String>()
        );
    }
    for format in [GlyphFormat::Alpha8, GlyphFormat::Rgba8] {
        for len in [0, 5, 9, 24, 64] {
            let mut cache = GlyphAtlasCache::new(32);
            let key = GlyphKey {
                face_index: 1,
                gid: 5,
                size_bits: 18f32.to_bits(),
            };
            let bmp = GlyphBitmap {
                width: 3,
                height: 2,
                bearing_x: 0,
                bearing_y: 0,
                format,
                pixels: (1..=len).collect(),
            };
            cache.place(key, &bmp, 1, &[]);
            let data = cache.take_uploads().pop().unwrap().bytes;
            println!(
                "pad {} {len} {}",
                format == GlyphFormat::Rgba8,
                data.iter().map(|x| format!("{x:02x}")).collect::<String>()
            );
        }
    }
}
