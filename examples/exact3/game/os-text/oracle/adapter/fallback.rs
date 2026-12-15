//! Deterministic zero-dependency 5×7 ASCII + procedural RGBA8 color-emoji badge
//! fallback for Linux/headless tests and shader baking.
#![forbid(unsafe_code)]

use exact_gpu_painter::{ExglLine, GlyphBitmap};

/// Face index used for 5×7 monochrome ASCII glyphs in the fallback backend.
pub const FALLBACK_ALPHA_FACE: u32 = 0;
/// Face index used for procedural 16×16 premultiplied RGBA8 emoji badges in the fallback backend.
pub const FALLBACK_COLOR_FACE: u32 = 1;

pub const COLOR_BADGE_BASE: u16 = 0xE000;
pub const BADGE_BOLT: u16 = COLOR_BADGE_BASE; // ⚡
pub const BADGE_FIRE: u16 = COLOR_BADGE_BASE + 1; // 🔥
pub const BADGE_SHIELD: u16 = COLOR_BADGE_BASE + 2; // 🛡 / 🛡️
pub const BADGE_STAR: u16 = COLOR_BADGE_BASE + 3; // ★ / ⭐

pub fn shape_line(text: &str, size_px: f32, color_rgba: u32, decorations: u8) -> ExglLine {
    crate::line(
        &crate::shape(text, &[], size_px, color_rgba, decorations),
        0,
    )
}
pub fn rasterize(face_index: u32, gid: u16, size_bits: u32) -> Option<GlyphBitmap> {
    let mut m = [0; 5];
    let mut pixels = vec![0; 1024];
    let n = crate::k::got_raster(face_index, gid.into(), size_bits, &mut m, &mut pixels).unwrap();
    if n == 0 {
        return None;
    }
    pixels.truncate(n as usize);
    Some(crate::decode::bitmap(m, pixels))
}
