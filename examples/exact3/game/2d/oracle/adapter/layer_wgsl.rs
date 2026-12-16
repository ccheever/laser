fn patch_shader(&self, source: String, hook: Option<LayerKinds>) -> String {
    let mut flags = 64
        | (self.layers[0].is_some() as u32)
        | ((self.layers[1].is_some() as u32) << 1)
        | ((self.shelf.is_some() as u32) << 2)
        | ((self.atlas.is_some() as u32) << 3);
    #[cfg(debug_assertions)]
    if let Some(shelf) = self.shelf.as_ref() {
        flags |= (shelf.seeded(ReadSeed::PlaceholderSampled) as u32) << 4;
        flags |= (shelf.seeded(ReadSeed::GlyphIndexEachVertex) as u32) << 5;
    }
    let mut sizes = [0; 8];
    for (pair, g) in sizes.chunks_exact_mut(2).zip(&self.glyphs) {
        pair.copy_from_slice(&g.size);
    }
    layer_patch(
        source,
        hook.is_some(),
        flags,
        self.glyph_sets.borrow().atlas,
        &sizes[..self.glyphs.len() * 2],
    )
}
