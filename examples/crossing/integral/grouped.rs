// Follow-up Rust control. Use the submitted natural Rust ABI and
// initialization discipline. Replace only its safe loop. No intrinsics.
#[inline]
fn scan(row: &[u32], mut prev: impl Iterator<Item = Pixel>, dst: &mut [Output]) {
    let (blocks, tail) = row.as_chunks::<4>();
    let (groups, rest) = dst.as_chunks_mut::<4>();
    let mut carry = [0u32; 4];
    for (pixels, out) in blocks.iter().zip(groups) {
        let [a, b, c, d] = pixels.map(|p| p.to_le_bytes().map(u16::from));
        let mut local = [[0u16; 4]; 4];
        for i in 0..4 {
            let ab = a[i] + b[i];
            local[0][i] = a[i];
            local[1][i] = ab;
            local[2][i] = ab + c[i];
            local[3][i] = ab + (c[i] + d[i]);
        }
        for ((partial, pixel), above) in local.into_iter().zip(out).zip(&mut prev) {
            for i in 0..4 {
                pixel[i].write(
                    above[i]
                        .wrapping_add(carry[i])
                        .wrapping_add(u32::from(partial[i])),
                );
            }
        }
        for i in 0..4 {
            carry[i] = carry[i].wrapping_add(u32::from(local[3][i]));
        }
    }
    for ((p, out), above) in tail.iter().zip(rest).zip(prev) {
        for (i, byte) in p.to_le_bytes().into_iter().enumerate() {
            carry[i] = carry[i].wrapping_add(u32::from(byte));
            out[i].write(above[i].wrapping_add(carry[i]));
        }
    }
}
