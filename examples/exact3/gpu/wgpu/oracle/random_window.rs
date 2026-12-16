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
    let original = Setup {
        format,
        mode,
        color_space,
        latency,
        usage: U::RENDER_ATTACHMENT,
    };
    let want=original.describe();
    let row=crate::k::WgWindowRow{format:(bits%3) as u32,space:((bits>>3)&1) as _,mode:((bits>>2)&1) as _,usage:original.usage.bits(),latency,color:(bits&1) as _};
    let read=bits & 16 != 0;
    let new_latency=1+(bits as u32%3);
    let candidate=crate::k::wg_candidate(&row,read,new_latency).unwrap();
    let mut expected=original;
    let mut held=Some(0);
    if read {
        arm_read(&mut expected,&mut held,&mut None,7,|_|Ok(())).unwrap();
    } else {
        set_latency(&mut expected,&mut held,new_latency,|_|Ok(())).unwrap();
    }
    assert_eq!((candidate.latency,candidate.usage),(expected.latency,expected.usage.bits()),"window candidate {bits}");
    assert_eq!((candidate.format,candidate.space,candidate.mode,candidate.color),(row.format,row.space,row.mode,row.color));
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
