// Diagnostic additions to the frozen Rust source. Reuse its exact SIMD
// operations but bound each load by an array and each store by a slice.
fn four(a: &[u32; 8], b: &[u32; 8]) -> [u32; 4] {
    // SAFETY: quad reads exactly eight elements per array. All bit
    // patterns of the four output lanes are initialized u32 values.
    unsafe { core::mem::transmute(quad(a.as_ptr(), b.as_ptr())) }
}

fn sliced<'a>(mut w: usize, mut src: &'a [u32], mut dst: &'a mut [MaybeUninit<u32>]) -> Option<()> {
    for _ in 0..4 {
        if w < 2 || w > u32::MAX as usize {
            return None;
        }
        let (level, next) = dst.split_at_mut_checked(src.len() / 4)?;
        let rows = src.chunks_exact(2 * w);
        let complete = level.len() % (w / 2) == 0;
        let outs = level.chunks_exact_mut(w / 2);
        if !rows.remainder().is_empty() || outs.len() != rows.len() || !complete {
            return None;
        }
        for (input, result) in rows.zip(outs) {
            let (a, b) = input.split_at_checked(w)?;
            let (aa, ra) = a.as_chunks::<8>();
            let (bb, rb) = b.as_chunks::<8>();
            let (dd, rd) = result.as_chunks_mut::<4>();
            for ((x, y), out) in aa.iter().zip(bb).zip(dd) {
                for (slot, n) in out.iter_mut().zip(four(x, y)) {
                    slot.write(n);
                }
            }
            for ((x, y), out) in ra
                .as_chunks::<2>()
                .0
                .iter()
                .zip(rb.as_chunks::<2>().0)
                .zip(rd)
            {
                let p = reduce(&x.map(u32::to_le_bytes), &y.map(u32::to_le_bytes));
                out.write(u32::from_le_bytes(p));
            }
        }
        // SAFETY: w is positive and even at all four levels. Each row
        // fills w/8 groups of four and the remaining (w%8)/2 words.
        src = unsafe { level.assume_init_ref() };
        dst = next;
        w /= 2;
    }
    Some(())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sliced_make(
    w: u32,
    h: u32,
    src: Read,
    out: Write,
    result: *mut u32,
) -> u32 {
    let mut ok = pixels(w, h, out.len) == Some(src.len);
    unsafe {
        if ok {
            ok = sliced(
                w as usize,
                slice::from_raw_parts(src.ptr, src.len as usize),
                slice::from_raw_parts_mut(out.ptr.cast(), out.len as usize),
            )
            .is_some();
        }
        result.write(ok.into());
    }
    0
}

// Same out-of-line, non-inlined calling boundary as both private rows.
// The C diagnostic passes two complete input rows, each 2*n words.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn paired(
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
            vst1q_u32(d.add(i / 2), quad(a.add(i), b.add(i)));
            i += 8;
        }
        tail(a.add(i), b.add(i), d.add(i / 2), w);
    }
    1
}
