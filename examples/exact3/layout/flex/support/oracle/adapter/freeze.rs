fn s_line_in(items: &[SimpleItem], capacity: i64, growing: bool, a: usize) -> Vec<u32> {
    let mut d = vec![capacity as u32, (capacity >> 32) as u32, growing as u32];
    for it in items {
        d.extend([
            it.base.raw() as u32,
            it.hypothetical.raw() as u32,
            it.min_content_main.raw() as u32,
            it.max[a].0 as u32,
            it.edges[a].raw() as u32,
            it.grow.to_bits(),
            it.shrink.to_bits(),
            it.flags as u32,
        ]);
    }
    d
}
fn s_targets(items: &[SimpleItem]) -> Vec<u32> {
    let mut q = Vec::with_capacity(items.len() * 5);
    for it in items {
        let p = it.through.to_bits();
        q.extend([
            it.target.raw() as u32,
            it.frozen as u32,
            p as u32,
            (p >> 32) as u32,
            it.viol_sign as i32 as u32,
        ]);
    }
    q
}
