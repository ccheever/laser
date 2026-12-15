#[derive(Default)]
pub(crate) struct Parts(u32);

#[cfg(not(exact_baked_shaders))]
pub(crate) fn numbers(parts: &mut Parts, shared: bool, fixed: bool) {
    parts.0 = crate::g2::g2_numbers(parts.0, shared, cfg!(debug_assertions) && fixed).unwrap();
}
#[cfg(not(exact_baked_shaders))]
pub(crate) fn shapes(parts: &mut Parts, narrow: bool, unwrapped: bool, rim: bool, radial: bool) {
    parts.0 = crate::g2::g2_shapes(parts.0, narrow, unwrapped, rim, radial).unwrap();
}
#[cfg(not(exact_baked_shaders))]
fn generate(mut call: impl FnMut(&mut [u8]) -> u32) -> String {
    let mut bytes = vec![0; 16384];
    loop {
        let size = call(&mut bytes);
        assert_ne!(
            size,
            u32::MAX,
            "shader patch marker missing or output too large"
        );
        if size as usize <= bytes.len() {
            bytes.truncate(size as usize);
            return String::from_utf8(bytes).unwrap();
        }
        bytes.resize(size as usize, 0);
    }
}
#[cfg(not(exact_baked_shaders))]
pub(crate) fn source(parts: Parts) -> String {
    generate(|b| crate::g2::g2_shader(parts.0, b).unwrap())
}
#[cfg(not(exact_baked_shaders))]
fn patch(source: String, op: u32) -> String {
    generate(|b| crate::g2::g2_patch(op, source.as_bytes(), b).unwrap())
}
#[cfg(not(exact_baked_shaders))]
pub(crate) fn patch_text(source: String) -> String {
    patch(source, 1)
}
#[cfg(not(exact_baked_shaders))]
pub(crate) fn patch_pixel(source: String, snapping: bool) -> String {
    patch(source, 2 + snapping as u32)
}
#[cfg(all(debug_assertions, not(exact_baked_shaders)))]
pub(crate) fn seed_depth(source: String, seed: crate::LayerDepthSeed) -> String {
    patch(source, 5 + seed as u32)
}
#[cfg(not(exact_baked_shaders))]
pub(crate) fn assemble(
    parts: Parts,
    cutout: bool,
    #[cfg(debug_assertions)] seed: Option<crate::LayerDepthSeed>,
    extras: impl FnOnce(String) -> String,
    layers: impl FnOnce(String) -> String,
) -> String {
    let mut wgsl = layers(extras(source(parts)));
    if cutout {
        wgsl = patch(wgsl, 4);
    }
    #[cfg(debug_assertions)]
    if let Some(s) = seed {
        wgsl = seed_depth(wgsl, s);
    }
    wgsl
}
