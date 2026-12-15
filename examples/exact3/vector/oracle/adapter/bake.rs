pub fn bake(plan: &exact_plan::Plan) -> Result<Vec<u8>, String> {
    use port_vector::ffi;
    let (records, refused) = lower::lower_plan(plan, None);
    let mut issues = vec![];
    let mut strings = vec![];
    for r in refused {
        issues.push(ffi::vector_Issue {
            site: r.site,
            message: r.what.len().try_into().unwrap(),
            fix: r.fix.len().try_into().unwrap(),
        });
        strings.extend(r.what.bytes());
        strings.extend(r.fix.bytes());
    }
    let mut data = vec![];
    let mut sources = vec![];
    for r in records {
        let t = record::record(&r.record);
        sources.push(ffi::vector_Source {
            site: r.site,
            words: t.len().try_into().unwrap(),
        });
        data.extend(t);
    }
    let mut tape = vec![0; data.len() + 2 * sources.len()];
    let mut tmp = vec![0; (4 * tape.len() + 128).max(strings.len() + 12 * issues.len())];
    let mut out = vec![0; tmp.len() + 32 * issues.len()];
    let result = ffi::vector_publish(
        &issues, &strings, &sources, &data, &mut tape, &mut tmp, &mut out,
    )
    .unwrap();
    out.truncate((result >> 32) as usize);
    match result as u32 {
        0 => Ok(out),
        32 => Err(String::from_utf8(out).unwrap()),
        _ => panic!("K adapter status {result}"),
    }
}
