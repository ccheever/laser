fn schema_probe(
    a: &[u64],
    b: &[u64],
    left: &[u64],
    right: &[u64],
    since: u64,
    first: bool,
    excess: bool,
    every: bool,
    order: &mut [u8],
) -> (u32, u64, u64, u64) {
    let r = crate::gc::gc_engine_window(a, b, left, right, since, first, excess, every, order).unwrap();
    (r.count, r.present, r.pages, r.probes)
}
