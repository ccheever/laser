// Same raw row contract as paired. Ask LLVM for the alternative
// deinterleaving load and two independent widening chains.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rsplit(
    a: *const u32,
    b: *const u32,
    d: *mut u32,
    n: u32,
    _groups: u32,
) -> u32 {
    let w = 2 * n as usize;
    let mut i = 0;
    unsafe {
        while i < (w & !7) {
            let x = vld2q_u32(a.add(i));
            let y = vld2q_u32(b.add(i));
            let (u, v) = (vreinterpretq_u8_u32(x.0), vreinterpretq_u8_u32(x.1));
            let (p, q) = (vreinterpretq_u8_u32(y.0), vreinterpretq_u8_u32(y.1));
            let lo = vaddq_u16(
                vaddl_u8(vget_low_u8(u), vget_low_u8(v)),
                vaddl_u8(vget_low_u8(p), vget_low_u8(q)),
            );
            let hi = vaddq_u16(vaddl_high_u8(u, v), vaddl_high_u8(p, q));
            let r = vrshrn_high_n_u16::<2>(vrshrn_n_u16::<2>(lo), hi);
            vst1q_u8(d.add(i / 2).cast(), r);
            i += 8;
        }
        tail(a.add(i), b.add(i), d.add(i / 2), w);
    }
    1
}
