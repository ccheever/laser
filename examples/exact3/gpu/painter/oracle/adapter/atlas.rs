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
    fn unpack(alpha: &[u64], color: &[u64], format: GlyphFormat, index: u32) -> CachedGlyph {
        let mut d = gp_engine::gp_Cached::default();
        assert!(gp_engine::gp_read_cache(alpha, color, format as u32, index, &mut d).unwrap());
        CachedGlyph {
            format,
            atlas_x: d.x as u16,
            atlas_y: d.y as u16,
            width: d.w as u16,
            height: d.h as u16,
            bearing_x: d.bx as i16,
            bearing_y: d.by as i16,
            shelf: d.shelf as usize,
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
        (p != 0).then(|| Self::unpack(&self.words, &self.words, self.format, p))
    }
}

// The bitmap belongs to the rasterizer. K chooses its bank, shelf,
// placement, padding dimensions and staging charge.
fn glyph_input(k: GlyphKey, b: &GlyphBitmap) -> gp_engine::gp_GlyphInput {
    gp_engine::gp_GlyphInput {
        key: packed_key(k),
        size: k.size_bits.into(),
        w: b.width,
        h: b.height,
        format: b.format as u32,
        bearing: b.bearing_x as u16 as u64 | ((b.bearing_y as u16 as u64) << 16),
    }
}
impl GlyphAtlasCache {
    fn insert_k(
        &mut self,
        key: GlyphKey,
        bitmap: &GlyphBitmap,
        submission: u64,
        in_flight: &[u64],
    ) -> CacheOutcome {
        let g = glyph_input(key, bitmap);
        let mut r = gp_engine::gp_Packing::default();
        for bank in [&mut self.alpha, &mut self.color] {
            let count = gp_engine::gp_bank_room(&bank.words).unwrap();
            bank.words.resize(count as usize, 0);
        }
        let status = gp_engine::gp_pack_cache(
            &mut self.alpha.words,
            &mut self.color.words,
            &g,
            submission,
            in_flight,
            &mut r,
        )
        .unwrap();
        match status {
            0 => {}
            1 => return CacheOutcome::Busy,
            2 => return CacheOutcome::TooLarge,
            _ => panic!("invalid atlas loan"),
        }
        let cached =
            ShelfAtlas::unpack(&self.alpha.words, &self.color.words, bitmap.format, r.entry);
        if r.bytes != 0 {
            let mut bytes = vec![0; usize::try_from(r.bytes).unwrap()];
            assert!(
                gp_engine::gp_pad(g.w, g.h, g.format == 1, &bitmap.pixels, &mut bytes).unwrap()
            );
            self.pending_uploads.push(GlyphUpload {
                format: bitmap.format,
                x: r.x,
                y: r.y,
                width: r.w,
                height: r.h,
                bytes,
            });
        }
        CacheOutcome::Hit {
            cached,
            upload_bytes: u32::try_from(r.charge).unwrap(),
        }
    }
}
