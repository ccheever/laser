#[cfg(test)]
pub(crate) fn random_setup(bits: u64) {
    use wgpu::{PresentMode as P, SurfaceColorSpace as C, TextureFormat as F, TextureUsages as U};
    let format = [F::Bgra8Unorm, F::Rgba8Unorm, F::Rgba16Float][bits as usize % 3];
    let mode = if bits & 4 == 0 { P::Fifo } else { P::Mailbox };
    let color_space = if bits & 8 == 0 {
        C::Auto
    } else {
        C::ExtendedSrgbLinear
    };
    let latency = (bits >> 32) as u32;
    let want = Setup {
        format,
        mode,
        color_space,
        latency,
        usage: U::RENDER_ATTACHMENT,
    }
    .describe();
    let mut out = [0; 192];
    let n = crate::k::wg_setup(
        format!("{format:?}").as_bytes(),
        format!("{color_space:?}").as_bytes(),
        format!("{mode:?}").as_bytes(),
        latency,
        &mut out,
    )
    .unwrap() as usize;
    assert_eq!(out.get(..n), Some(want.as_bytes()), "setup {bits}");
}
