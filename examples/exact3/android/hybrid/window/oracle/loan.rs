use super::*;
use exact_core_engine::KeyboardPolicy;
pub fn resize(
    x: Viewport,
    bars: SafeAreaInsets,
    keyboard: f32,
    policy: Option<KeyboardPolicy>,
    safe: bool,
) -> [u32; 10] {
    [
        x.width.to_bits(),
        x.height.to_bits(),
        x.font.to_bits(),
        bars.top.to_bits(),
        bars.right.to_bits(),
        bars.bottom.to_bits(),
        bars.left.to_bits(),
        keyboard.to_bits(),
        policy.map_or(0, |p| 1 + p as u32),
        safe as u32 | ((cfg!(target_arch = "aarch64") as u32) << 1),
    ]
}
pub fn view(x: &[u32]) -> Viewport {
    Viewport {
        width: f32::from_bits(x[0]),
        height: f32::from_bits(x[1]),
        font: f32::from_bits(x[2]),
    }
}
pub fn insets(x: &[u32]) -> SafeAreaInsets {
    SafeAreaInsets {
        top: f32::from_bits(x[3]),
        right: f32::from_bits(x[4]),
        bottom: f32::from_bits(x[5]),
        left: f32::from_bits(x[6]),
    }
}
pub fn slots(
    url: &str,
    insets: SafeAreaInsets,
    kept: Option<&[u8]>,
    nav: Option<&[u8]>,
) -> [u64; 4] {
    [
        url.len() as u64,
        (cfg!(exact_native) && insets != SafeAreaInsets::default()) as u64,
        kept.map_or(0, |x| x.len() as u64),
        nav.map_or(0, |x| x.len() as u64),
    ]
}
