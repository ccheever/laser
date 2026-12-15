//! Fail-closed little-endian binary decoders for host OS text bridge packets:
//! - `"EXSL"` (`shape_line`): shaped line metrics + positioned glyph entries
//! - `"EXOG"` (`rasterize_glyph`): rasterized `Alpha8` or premultiplied `Rgba8` glyph bitmap
use crate::k;

use exact_gpu_painter::{GlyphBitmap, GlyphFormat};

pub const EXSL_MAGIC: [u8; 4] = *b"EXSL";
pub const EXOG_MAGIC: [u8; 4] = *b"EXOG";

/// Maximum glyph bitmap width/height fitting inside `GLYPH_ATLAS_DIM = 256` with 1 px gutter.
pub const MAX_GLYPH_DIM: u32 = 254;
/// Maximum glyphs accepted in one shaped line packet to bound allocation.
pub const MAX_LINE_GLYPHS: usize = 4096;
/// Flag bit 0 on a shaped glyph indicating its resolved face is a color font (e.g. emoji).
pub const GLYPH_FLAG_COLOR: u16 = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecodedShapedGlyph {
    pub face_index: u32,
    pub gid: u16,
    pub flags: u16,
    pub x: f32,
    pub y: f32,
    pub advance: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DecodedShapedLine {
    pub ascent: f32,
    pub descent: f32,
    pub leading: f32,
    pub total_advance: f32,
    pub glyphs: Vec<DecodedShapedGlyph>,
}

pub fn decode_shaped_line(raw: &[u8]) -> Option<DecodedShapedLine> {
    u32::try_from(raw.len()).ok()?;
    let n = k::got_line_words(raw).unwrap();
    let mut w = vec![0; n as usize];
    if k::got_decode_line(raw, &mut w).unwrap() == 0 {
        return None;
    }
    let f = f32::from_bits;
    let glyphs = w[5..]
        .chunks_exact(5)
        .map(|g| DecodedShapedGlyph {
            face_index: g[0],
            gid: g[1] as u16,
            flags: (g[1] >> 16) as u16,
            x: f(g[2]),
            y: f(g[3]),
            advance: f(g[4]),
        })
        .collect();
    Some(DecodedShapedLine {
        ascent: f(w[0]),
        descent: f(w[1]),
        leading: f(w[2]),
        total_advance: f(w[3]),
        glyphs,
    })
}
pub fn encode_shaped_line(line: &DecodedShapedLine) -> Vec<u8> {
    let bytes = line
        .glyphs
        .len()
        .checked_mul(20)
        .and_then(|n| n.checked_add(24))
        .filter(|&n| u32::try_from(n).is_ok())
        .expect("EXSL packet length");
    let mut w = vec![
        line.ascent.to_bits(),
        line.descent.to_bits(),
        line.leading.to_bits(),
        line.total_advance.to_bits(),
        u32::try_from(line.glyphs.len()).expect("EXSL glyph count"),
    ];
    for g in &line.glyphs {
        w.extend([
            g.face_index,
            u32::from(g.gid) | (u32::from(g.flags) << 16),
            g.x.to_bits(),
            g.y.to_bits(),
            g.advance.to_bits(),
        ]);
    }
    let mut dst = vec![0; bytes];
    let n = k::got_encode_line(&w, &mut dst).unwrap();
    dst.truncate(n as usize);
    dst
}
pub(crate) fn bitmap(m: [u32; 5], pixels: Vec<u8>) -> GlyphBitmap {
    GlyphBitmap {
        width: m[0],
        height: m[1],
        bearing_x: m[2] as i16,
        bearing_y: m[3] as i16,
        format: [GlyphFormat::Alpha8, GlyphFormat::Rgba8][m[4] as usize],
        pixels,
    }
}
pub fn decode_rasterized_glyph(raw: &[u8]) -> Option<GlyphBitmap> {
    u32::try_from(raw.len()).ok()?;
    let n = k::got_bitmap_len(raw).unwrap();
    let mut p = vec![0; n as usize];
    let mut m = [0; 5];
    if k::got_decode_bitmap(raw, &mut m, &mut p).unwrap() == 0 {
        return None;
    }
    Some(bitmap(m, p))
}
pub fn encode_rasterized_glyph(bmp: &GlyphBitmap) -> Vec<u8> {
    let m = [
        bmp.width,
        bmp.height,
        bmp.bearing_x as u32,
        bmp.bearing_y as u32,
        u32::from(bmp.format == GlyphFormat::Rgba8),
    ];
    let bytes = bmp
        .pixels
        .len()
        .checked_add(20)
        .filter(|&n| u32::try_from(n).is_ok())
        .expect("EXOG packet length");
    let mut dst = vec![0; bytes];
    let n = k::got_encode_bitmap(&m, &bmp.pixels, &mut dst).unwrap();
    dst.truncate(n as usize);
    dst
}
