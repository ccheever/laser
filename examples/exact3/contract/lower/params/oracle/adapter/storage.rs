fn cache_step(job: &mut [u32; 7], op: u32, source: [bool; 3], parsed: bool) -> u32 {
    let [design, packages, theme] = source.map(|x| if x { 0 } else { u32::MAX });
    cl_ffi::cl_var_tokens_cache(op, design, packages, theme, parsed, 0, job).unwrap()
}
fn note_sources(design: bool, packages: bool, theme: bool) -> [u32; 7] {
    let mut job = [0; 7];
    assert_eq!(cache_step(&mut job, 0, [design, packages, theme], false), 1);
    job
}
fn carried_ids(own: &[Span], extra: &[Span], rows: &[u32]) -> Vec<u32> {
    let spans: Vec<u8> = own
        .iter()
        .chain(extra)
        .flat_map(|s| [s.line, s.col, s.end_col, s.source_id])
        .flat_map(u32::to_le_bytes)
        .collect();
    let mut selected = vec![0; rows.len() / 3];
    let mut keys = vec![0; own.len() * 4 + 2];
    let mut slots = vec![0; keys.len()];
    let mut ids = vec![0; own.len() + extra.len()];
    let n = cl_ffi::cl_var_tokens_carried(
        &spans,
        own.len().try_into().unwrap(),
        rows,
        &mut keys,
        &mut slots,
        &mut ids,
        &mut selected,
    )
    .unwrap();
    assert!(n as usize <= selected.len());
    selected.truncate(n as usize);
    selected
}
