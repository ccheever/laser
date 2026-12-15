struct ShelfAtlas {
    format: GlyphFormat,
    dim: u32,
    words: Vec<u64>,
}

fn packed_key(k: GlyphKey) -> u64 {
    ((k.face_index as u64) << 16) | k.gid as u64
}

impl ShelfAtlas {
    fn new(dim: u32, format: GlyphFormat) -> Self {
        let mut a = Self {
            dim,
            format,
            words: vec![0; 16],
        };
        a.clear();
        a
    }
    fn clear(&mut self) {
        assert!(gp_engine::gp_bank_init(&mut self.words, self.dim).unwrap())
    }
    fn rebind_submission(&mut self, old: u64, new: u64) {
        assert!(gp_engine::gp_bank_rebind(&mut self.words, old, new).unwrap())
    }
    fn contains(&self, k: GlyphKey) -> bool {
        gp_engine::gp_find(&self.words, packed_key(k), k.size_bits as u64).unwrap() != 0
    }
    fn unpack(&self, index: u32) -> CachedGlyph {
        let d = &self.words[index as usize..];
        CachedGlyph {
            format: self.format,
            atlas_x: d[4] as u16,
            atlas_y: (d[4] >> 32) as u16,
            width: d[2] as u16,
            height: (d[2] >> 32) as u16,
            bearing_x: d[3] as i16,
            bearing_y: (d[3] >> 16) as i16,
            shelf: d[5] as usize,
        }
    }
    fn get(&mut self, k: GlyphKey, submission: u64) -> Option<CachedGlyph> {
        let p = gp_engine::gp_place(
            &mut self.words,
            packed_key(k),
            k.size_bits as u64,
            0,
            0,
            submission,
            &[],
            true,
        )
        .unwrap();
        (p != 0).then(|| self.unpack(p))
    }
    fn insert(
        &mut self,
        k: GlyphKey,
        b: &GlyphBitmap,
        submission: u64,
        flight: &[u64],
        uploads: &mut Vec<GlyphUpload>,
    ) -> CacheOutcome {
        let resident = self.contains(k);
        let len = 16 + 5 * self.words[3] as usize + 6 * self.words[4] as usize;
        if self.words.len() < len {
            self.words.resize(len, 0);
        }
        let p = gp_engine::gp_place(
            &mut self.words,
            packed_key(k),
            k.size_bits as u64,
            b.width as u64 | ((b.height as u64) << 32),
            b.bearing_x as u16 as u64 | ((b.bearing_y as u16 as u64) << 16),
            submission,
            flight,
            false,
        )
        .unwrap();
        match p {
            1 => return CacheOutcome::Busy,
            2 => return CacheOutcome::TooLarge,
            0 | 3 | 4 => panic!("invalid atlas loan"),
            _ => {}
        }
        let cached = self.unpack(p);
        if resident {
            return CacheOutcome::Hit {
                cached,
                upload_bytes: 0,
            };
        }
        let rgba = self.format == GlyphFormat::Rgba8;
        let (width, height) = (b.width + 1, b.height + 1);
        let mut bytes = vec![0; width as usize * height as usize * if rgba { 4 } else { 1 }];
        assert!(gp_engine::gp_pad(b.width, b.height, rgba, &b.pixels, &mut bytes).unwrap());
        uploads.push(GlyphUpload {
            format: self.format,
            x: self.words[p as usize + 4] as u32,
            y: (self.words[p as usize + 4] >> 32) as u32,
            width,
            height,
            bytes,
        });
        CacheOutcome::Hit {
            cached,
            upload_bytes: glyph_upload_staging_bytes(b),
        }
    }
}
