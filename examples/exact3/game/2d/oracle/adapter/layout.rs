pub(crate) trait GlyphSource {
    fn line_height(&self) -> f32;
    fn layout_words(&self, text: &Text, dst: &mut [u32]) -> u32;
}
pub(crate) struct BuiltinSet {
    #[cfg(debug_assertions)]
    advance: Option<f32>,
}
impl GlyphSource for BuiltinSet {
    fn line_height(&self) -> f32 {
        font::LINE_HEIGHT
    }
    fn layout_words(&self, text: &Text, dst: &mut [u32]) -> u32 {
        #[cfg(debug_assertions)]
        let advance = self.advance;
        #[cfg(not(debug_assertions))]
        let advance: Option<f32> = None;
        crate::g2::g2_builtin_layout(
            text.string().as_bytes(),
            text.size.to_bits(),
            text.line_gap.to_bits(),
            text.alignment as u32,
            advance.is_some() as u32,
            advance.unwrap_or_default().to_bits(),
            dst,
        )
        .unwrap()
    }
}
impl GlyphSource for PreparedSet {
    fn line_height(&self) -> f32 {
        self.line_height
    }
    fn layout_words(&self, text: &Text, dst: &mut [u32]) -> u32 {
        let mut glyphs = Vec::with_capacity(self.glyphs.len() * 8);
        for g in &self.glyphs {
            glyphs.push(g.character as u32);
            glyphs.extend(g.cell);
            glyphs.extend([
                g.advance.to_bits(),
                g.offset.x.to_bits(),
                g.offset.y.to_bits(),
            ]);
        }
        let mut pairs = Vec::with_capacity(self.kerning.len() * 3);
        for &((a, b), k) in &self.kerning {
            pairs.extend([a as u32, b as u32, k.to_bits()]);
        }
        crate::g2::g2_layout(crate::last_zero(),
            text.string().as_bytes(),
            text.size.to_bits(),
            text.line_gap.to_bits(),
            text.alignment as u32,
            self.line_height.to_bits(),
            self.baseline.to_bits(),
            u32::try_from(self.replacement).expect("glyph index exceeds u32"),
            &glyphs,
            &pairs,
            dst,
        )
        .unwrap()
    }
}
fn validate_text(text: &Text) {
    match crate::g2::g2_validate_text(text.size.to_bits(), text.line_gap.to_bits()).unwrap() {
        0 => (),
        281 => crate::refusal::text_size(text.size),
        282 => crate::refusal::text_gap(text.line_gap),
        _ => unreachable!(),
    }
}
pub(crate) fn layout_each(
    text: &Text,
    set: &dyn GlyphSource,
    emit: &mut dyn FnMut(LaidGlyph),
) -> TextSummary {
    validate_text(text);
    let mut words = [0; 7 + 128 * 12];
    assert_eq!(set.layout_words(text, &mut words), 0);
    let f = |b: u32| f32::from_bits(b);
    for r in words[7..].chunks_exact(12).take(words[5] as usize) {
        emit(LaidGlyph {
            part: r[0],
            glyph: Glyph::new(
                char::from_u32(r[1]).unwrap(),
                r[2..6].try_into().unwrap(),
                f(r[6]),
                Vec2::new(f(r[7]), f(r[8])),
            ),
            at: Vec2::new(f(r[9]), f(r[10])),
            replacement: r[11] != 0,
        });
    }
    TextSummary {
        rect: std::array::from_fn(|i| f(words[i])),
        lines: words[4] as u8,
        characters: words[5] as u8,
        replaced: words[6] as u8,
    }
}
