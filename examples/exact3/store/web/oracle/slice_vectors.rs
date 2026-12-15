pub(super) fn held(frozen: bool, from: usize, to: usize) -> Merging {
    Merging {
        frozen,
        from,
        to,
        after: vec![10],
        narrowed: vec![],
        kept: vec![],
    }
}
