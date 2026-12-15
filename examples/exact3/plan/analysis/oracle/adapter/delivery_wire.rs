pub(super) fn wire(v: &Delivery) -> Vec<u8> {
    let mut b = v.seq.to_le_bytes().to_vec();
    b.extend(v.embedded_seq.to_le_bytes());
    b.extend([v.staged as u8, v.sunset.is_some() as u8]);
    for s in [
        &v.version,
        &v.build_number,
        &v.compatibility_id,
        &v.store.to_string(),
        &v.stream,
        v.sunset.as_deref().unwrap_or(""),
    ] {
        super::put(&mut b, s)
    }
    for list in [&v.executors, &v.interpreted] {
        let mut items = vec![];
        for s in list {
            super::put(&mut items, s)
        }
        b.extend((u32::try_from(items.len()).unwrap()).to_le_bytes());
        b.extend(items)
    }
    b
}
pub(super) fn args(v: &Delivery, s: &str) -> Vec<u8> {
    let state = wire(v);
    let mut b = (u32::try_from(state.len()).unwrap()).to_le_bytes().to_vec();
    b.extend(state);
    b.extend(s.as_bytes());
    b
}
