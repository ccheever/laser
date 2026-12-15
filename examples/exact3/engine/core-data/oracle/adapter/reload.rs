pub fn extract_settled_resources(book: &dyn Book) -> Vec<SettledResourceArgs> {
    let data = as_terminal_data(book);
    let mut rows = Vec::new();
    let mut source = Vec::new();
    let mut args = Vec::new();
    for (i, r) in data
        .into_iter()
        .flat_map(|d| d.resources.iter())
        .enumerate()
    {
        let flags = crate::k::cd_reload_flags(
            r.source.as_bytes(),
            r.family.is_some(),
            r.held.closed,
            r.held.active.is_some(),
            r.held.asked.is_some(),
        )
        .unwrap();
        let id = u32::try_from(i).unwrap();
        rows.extend([flags, id, id]);
        source.push(r.source.as_bytes());
        args.push(r.held.asked.as_ref());
    }
    let mut selected = vec![0; rows.len()];
    let n = crate::k::cd_extract_settled_resources(data.is_some(), &rows, &mut selected).unwrap()
        as usize;
    selected[..3 * n]
        .chunks_exact(3)
        .map(|r| {
            let name = source[r[1] as usize];
            let values = args[r[2] as usize].unwrap();
            let raw = Value::record(values.clone()).to_bytes();
            let mut copy = vec![0; raw.len() + name.len()];
            assert!(crate::k::cd_reload_snapshot(name, &raw, &mut copy).unwrap());
            let (s, a) = copy.split_at(name.len());
            let Value::Record(fields) = Value::from_bytes(a).unwrap() else {
                unreachable!()
            };
            SettledResourceArgs {
                index: r[0] as usize,
                source: core::str::from_utf8(s).unwrap().into(),
                args: fields.to_vec(),
            }
        })
        .collect()
}
pub fn drain_live_tickets(book: &dyn Book) -> Vec<u64> {
    let data = as_terminal_data(book);
    let keys: Vec<_> = data
        .into_iter()
        .flat_map(|d| d.live.keys().copied())
        .collect();
    let mut out = vec![0; keys.len()];
    let n = crate::k::cd_drain_live_tickets(data.is_some(), &keys, &mut out).unwrap();
    out.truncate(n as usize);
    out
}
pub fn queued_work_count(book: &dyn Book) -> usize {
    let data = as_terminal_data(book);
    let (calls, http) = data.map_or((0, 0), |d| (d.issued.len(), d.http.len()));
    crate::k::cd_queued_work_count(
        data.is_some(),
        calls.try_into().unwrap(),
        http.try_into().unwrap(),
    )
    .unwrap() as usize
}
pub fn set_initial_terminal_surface(book: &mut dyn Book, sample: terminal_surface::Sample) {
    let data = as_terminal_data_mut(book);
    let present = data.is_some();
    let slot = data.and_then(|d| d.terminal_surface.as_mut());
    let selected =
        crate::k::cd_set_initial_terminal_surface(present, slot.is_some(), 0, 1).unwrap();
    if selected == 1 {
        slot.unwrap().install(&sample);
    }
}
