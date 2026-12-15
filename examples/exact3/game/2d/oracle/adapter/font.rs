use crate::{g2 as k, Glyph, GlyphSet, GlyphSetId, Vec2};

include!("metrics.rs");

pub(crate) fn place_glyph(scale: f32, baseline: f32, pen: Vec2, g: &Glyph) -> Vec2 {
    let bits = k::g2_place(
        scale.to_bits(),
        baseline.to_bits(),
        pen.x.to_bits(),
        pen.y.to_bits(),
        g.offset.x.to_bits(),
        g.offset.y.to_bits(),
        g.cell[3],
    )
    .unwrap();
    Vec2::new(
        f32::from_bits(bits as u32),
        f32::from_bits((bits >> 32) as u32),
    )
}

pub fn builtin_glyph(ch: char) -> Option<Glyph> {
    let mut words = [0; 8];
    k::g2_builtin_glyph(ch as u32, 0, 0, &mut words)
        .unwrap()
        .then(|| {
            Glyph::new(
                ch,
                words[1..5].try_into().unwrap(),
                f32::from_bits(words[5]),
                Vec2::new(f32::from_bits(words[6]), f32::from_bits(words[7])),
            )
        })
}
#[cfg(debug_assertions)]
pub(crate) fn seed_advance(mut glyph: Glyph, advance: Option<f32>) -> Glyph {
    glyph.advance = f32::from_bits(
        k::g2_advance(
            glyph.advance.to_bits(),
            advance.is_some() as u32,
            advance.unwrap_or_default().to_bits(),
        )
        .unwrap(),
    );
    glyph
}

fn bitmap(ch: char, numbers: u32) -> Option<[u8; 7]> {
    let bits = k::g2_bitmap(ch as u32, numbers).unwrap();
    (bits != u64::MAX).then(|| bits.to_le_bytes()[..7].try_into().unwrap())
}
pub fn builtin_glyph_bitmap(ch: char) -> Option<[u8; 7]> {
    bitmap(ch, 0)
}
pub fn glyph_bitmap(ch: char) -> Option<[u8; 7]> {
    bitmap(ch, 1)
}
pub(crate) fn glyph_char(i: u8) -> Option<char> {
    match k::g2_char(i.into()).unwrap() {
        0 => None,
        c => char::from_u32(c),
    }
}
fn raster(numbers: u32, size: [u32; 2]) -> Vec<u8> {
    let mut rgba = vec![0; (size[0] * size[1] * 4) as usize];
    assert!(k::g2_raster(numbers, &mut rgba).unwrap());
    rgba
}
pub(crate) fn ascii_atlas_rgba() -> Vec<u8> {
    raster(0, ASCII_ATLAS_SIZE)
}
pub(crate) fn font_atlas_rgba() -> Vec<u8> {
    raster(1, FONT_ATLAS_SIZE)
}
pub(crate) fn ascii_set() -> GlyphSet {
    let mut words = [0; 760];
    let n = k::g2_ascii_set(&mut words).unwrap() as usize;
    let glyphs = words
        .chunks_exact(8)
        .take(n)
        .map(|w| {
            Glyph::new(
                char::from_u32(w[0]).unwrap(),
                w[1..5].try_into().unwrap(),
                f32::from_bits(w[5]),
                Vec2::new(f32::from_bits(w[6]), f32::from_bits(w[7])),
            )
        })
        .collect();
    GlyphSet::new(
        GlyphSetId::BUILTIN,
        ASCII_ATLAS_SIZE,
        ascii_atlas_rgba(),
        LINE_HEIGHT,
        BASELINE,
        char::from_u32(k::g2_font_metric(6).unwrap()).unwrap(),
        glyphs,
    )
}
pub(crate) fn format_number(n: &crate::Number, ignore: bool) -> Vec<(u8, u32)> {
    let mut bytes = [0; 513];
    let len = k::g2_format(
        n.value as u64,
        n.digits.into(),
        n.decimals.into(),
        n.zero_pad as u32,
        n.percent as u32,
        n.minutes_seconds as u32,
        ignore as u32,
        &mut bytes,
    )
    .unwrap();
    bytes[..len as usize]
        .iter()
        .enumerate()
        .map(|(i, &g)| (g, i as u32))
        .collect()
}
