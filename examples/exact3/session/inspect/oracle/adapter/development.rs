    file: &str,
    line: u32,
    col: u32,
) -> Result<Vec<(u64, contract::DevelopmentLocation)>, Diagnostic> {
    let (plan, map) = mapped(r, sources, session)?;
    let bytes = plan.encode();
    let table = map.development_table(&bytes, &r.cwd).map_err(failure)?;
    let capacity = table.len() / 37;
    let mut index = vec![0; capacity + 1];
    let mut hits = vec![0; capacity];
    let mut places = vec![0; capacity * 8];
    let n = k::ses_inspect_sites(&table, &bytes, file.as_bytes(), line, col,
        &mut index, &mut hits, &mut places).unwrap();
    if n < 0 {
        return Err(failure(inspect_string(|dst| k::cli_loc_error(n, dst))));
    }
    Ok(hits.into_iter().take(n as usize).zip(places.chunks_exact(8)).map(|(id, row)| {
        let path = &table[row[0] as usize..][..row[1] as usize];
        (id, contract::DevelopmentLocation {
            path: std::str::from_utf8(path).unwrap().into(),
            range: row[2..4].try_into().unwrap(),
            position: row[4..8].try_into().unwrap(),
        })
    }).collect())
}
