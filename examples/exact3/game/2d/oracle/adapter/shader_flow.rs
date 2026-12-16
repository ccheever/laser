// The borrowed input strings are independent of the 2D shader body.
mod exact_game_fx {
    pub const LOCAL_WGSL: &str = "fn local() {}";
    pub const REGION_VERTEX: &str = "if region {";
    pub const REGION_PICTURE: &str = "fn sample_picture() {}";
}
use std::sync::atomic::{AtomicBool, Ordering};
static CHANGE: AtomicBool = AtomicBool::new(false);
mod g2 {
    use super::*;
    fn alter(dst: &mut [u8], n: u32, word: &[u8]) {
        if n as usize > dst.len() || !CHANGE.load(Ordering::Relaxed) {
            return;
        }
        let start = dst[..n as usize]
            .windows(word.len())
            .position(|w| w == word)
            .unwrap();
        dst[start] = b'X';
    }
    pub fn g2_layer_shader(
        src: &[u8],
        hook: bool,
        flags: u32,
        w: u32,
        h: u32,
        sizes: &[u32],
        dst: &mut [u8],
    ) -> Result<u32, native::LaserError> {
        let n = native::g2_layer_shader(src, hook, flags, w, h, sizes, dst)?;
        alter(dst, n, b"glyph_kept_1");
        Ok(n)
    }
    pub fn g2_particle_shader(
        src: &[u8],
        local: &[u8],
        vertex: &[u8],
        picture: &[u8],
        regions: bool,
        dst: &mut [u8],
    ) -> Result<u32, native::LaserError> {
        let n = native::g2_particle_shader(src, local, vertex, picture, regions, dst)?;
        alter(dst, n, b"fx_word");
        Ok(n)
    }
}
// LAYER
struct Other;
impl Other {
    fn patch_shader(&self, src: String, _: u32) -> String {
        src
    }
}
struct Producer<const REGIONS: bool> {
    other: Other,
}
impl<const REGIONS: bool> Producer<REGIONS> {
    // PARTICLE
}
fn observe(draw: impl Fn() -> String, word: &str) {
    CHANGE.store(false, Ordering::Relaxed);
    let mut expected = draw().into_bytes();
    let i = expected
        .windows(word.len())
        .position(|b| b == word.as_bytes())
        .unwrap();
    expected[i] = b'X';
    CHANGE.store(true, Ordering::Relaxed);
    assert_eq!(draw().as_bytes(), expected);
}
fn main() {
    let mut layers = 0;
    for n in 1..=4 {
        observe(
            || {
                layer_patch(
                    "struct VertexOut".repeat(4),
                    false,
                    68,
                    [475, 7],
                    &[3; 8][..2 * n],
                )
            },
            "glyph_kept_1",
        );
        layers += 1;
    }
    let mut particles = 0;
    for regions in [false, true] {
        observe(
            || {
                if regions {
                    Producer::<true> { other: Other }.patch_shader(String::new(), 0)
                } else {
                    Producer::<false> { other: Other }.patch_shader(String::new(), 0)
                }
            },
            "fx_word",
        );
        particles += 1;
    }
    println!("{layers} {particles}");
}
