fn ibx_visit(base: usize, end: usize) -> impl Iterator<Item = usize> {
    let mut cursor = [0u64];
    std::iter::from_fn(move || {
        let slot = crate::k::ibx_visit(&mut cursor, base as u64, end as u64).unwrap();
        (slot != u64::MAX).then_some(slot as usize)
    })
}
