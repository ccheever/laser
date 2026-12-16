fn route_capacity(n: usize) -> usize {
    n.min(u32::MAX as usize)
}
fn route_grow(n: usize) -> Option<usize> {
    let next = route_capacity(n.saturating_mul(2));
    (next > n).then_some(next)
}
