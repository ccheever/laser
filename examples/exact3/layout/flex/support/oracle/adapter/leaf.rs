fn leaf_input(it: &SimpleItem, a: usize, max: bool) -> [u32; 27] {
    [
        a as u32,
        max as u32,
        it.target.raw() as u32,
        it.cross_known.0 as u32,
        it.edges[0].raw() as u32,
        it.edges[1].raw() as u32,
        it.min[0].raw() as u32,
        it.min[1].raw() as u32,
        it.max[0].0 as u32,
        it.max[1].0 as u32,
        it.flags as u32,
        it.nat_w.raw() as u32,
        it.nat_h.raw() as u32,
        it.nat_block_cap.0 as u32,
        it.nat_baseline.is_some() as u32,
        raw(it.nat_baseline),
        it.padding.top.raw() as u32,
        it.border.top.raw() as u32,
        it.cross_used.raw() as u32,
        it.baseline.is_some() as u32,
        raw(it.baseline),
        0,
        0,
        0,
        0,
        0,
        0,
    ]
}
fn leaf_result(d: &mut [u32], answer: Option<(U, U, U, Option<U>)>) {
    if let Some((_, w, h, b)) = answer {
        d[21..26].copy_from_slice(&[
            1,
            w.raw() as u32,
            h.raw() as u32,
            b.is_some() as u32,
            raw(b),
        ]);
    } else {
        d[21] = 3;
    }
}
