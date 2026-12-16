fn schema_probe(
    a: &[u64],
    b: &[u64],
    left: &[u64],
    right: &[u64],
    since: u64,
    first: bool,
    excess: bool,
    every: bool,
) -> (u64, u64, u64, u64) {
    let r = crate::gc::gc_engine_window(a, b, left, right, since, first, excess, every).unwrap();
    (r.changed, r.present, r.pages, r.probes)
}
