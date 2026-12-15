fn lo_selection_span(text: &mut String, s: &str) -> u64 {
    let span = (text.len() as u64) << 32 | s.len() as u64;
    text.push_str(s);
    span
}

fn lo_selection_inputs(
    units: &[Unit],
    changed: &BTreeSet<String>,
    controls: Option<&BTreeMap<String, Vec<bool>>>,
) -> (Vec<u8>, Vec<u64>, Vec<u8>, String) {
    let rows = units
        .iter()
        .map(|u| {
            let gate = u.gate.map_or(0, |v| 1 + v as u8);
            gate + 4 * u.package.is_some() as u8
        })
        .collect();
    let mut keys = Vec::new();
    let mut hits = Vec::new();
    let mut text = String::new();
    for path in changed {
        keys.push(lo_selection_span(&mut text, path));
        let span = controls.and_then(|m| m.get(path)).map(|row| {
            let span = (hits.len() as u64) << 32 | row.len() as u64;
            hits.extend(row.iter().map(|v| *v as u8));
            span
        });
        keys.push(span.unwrap_or(u64::MAX));
    }
    (rows, keys, hits, text)
}
