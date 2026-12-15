fn lo_event_key(start: usize, end: usize) -> u64 {
    (start as u64) << 32 | end as u64
}

fn lo_event_inputs(
    units: &Units,
    paths: &Paths<'_>,
    mut owner: impl FnMut(usize, u32, &[u64], &str, &mut Vec<u64>),
) -> (Vec<u64>, Vec<u64>, Vec<u64>, String) {
    let mut keys = Vec::new();
    let mut rows = Vec::new();
    let mut owners = Vec::new();
    let mut text = String::new();
    for (i, u) in units.units.iter().enumerate() {
        let start = keys.len();
        for path in &u.paths {
            let span = paths
                .prefixes
                .get(path.as_str())
                .map_or(0, |p| lo_event_key(p.start, p.end));
            keys.extend([lo_event_key(text.len(), path.len()), span]);
            text.push_str(path);
        }
        let base = owners.len();
        let gate = match u.gate {
            None => 0,
            Some(false) => 1,
            Some(true) => 2,
        };
        owner(i, gate, &keys[start..], &text, &mut owners);
        rows.extend([
            gate as u64,
            lo_event_key(start, keys.len() - start),
            lo_event_key(base, owners.len() - base),
        ]);
    }
    (rows, keys, owners, text)
}
