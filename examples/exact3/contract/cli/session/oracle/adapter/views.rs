use session_bindings::ffi as k;

pub(crate) fn lookup<'a>(
    map: &'a BTreeMap<PathBuf, Arc<str>>,
    raw: &Path,
    canonical: &Path,
) -> Option<&'a str> {
    let values = [map.get(raw), map.get(canonical)];
    let mut entries = Vec::new();
    for (i, v) in values.iter().enumerate() {
        if v.is_some() {
            entries.extend([i as u32, i as u32])
        }
    }
    let which = k::cli_compile_session_contract_overlay(&entries, (entries.len() / 2) as u32, 0, 1)
        .unwrap();
    values
        .get(which as usize)
        .copied()
        .flatten()
        .map(Arc::as_ref)
}

fn observe(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut order = paths.iter().collect::<Vec<_>>();
    order.sort_unstable();
    let mut ids = vec![0; paths.len()];
    for (i, p) in paths.iter().enumerate() {
        let id = order.binary_search(&p).unwrap() as u32;
        assert_eq!(
            k::cli_compile_session_record_input_lookup(&mut ids, i as u32, id, true).unwrap(),
            i as u32 + 1
        );
    }
    let n = k::cli_compile_session_observe_source_paths(&mut ids, 0, paths.len() as u32).unwrap();
    ids[..n as usize]
        .iter()
        .map(|&i| order[i as usize].to_path_buf())
        .collect()
}
