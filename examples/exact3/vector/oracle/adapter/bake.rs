pub fn bake(plan: &exact_plan::Plan) -> Result<Vec<u8>, String> {
    let (records, refused) = lower::lower_plan(plan, None);
    let mut errors = vec![];
    for r in &refused {
        errors.extend(r.site.to_le_bytes());
        for s in [&r.what, &r.fix] {
            errors.extend((u32::try_from(s.len()).expect("length exceeds u32")).to_le_bytes());
            errors.extend(s.as_bytes())
        }
    }
    let mut input = vec![];
    for r in records {
        let t = record::record(&r.record);
        input.extend([r.site, u32::try_from(t.len()).expect("length exceeds u32")]);
        input.extend(t);
    }
    let mut tmp = vec![0; input.len() * 4 + 128];
    let mut out = vec![0; tmp.len() + errors.len() + 32 * refused.len()];
    let result = port_vector::ffi::vector_bake(&input, &errors, &mut tmp, &mut out).unwrap();
    out.truncate((result >> 32) as usize);
    match result as u32 {
        0 => Ok(out),
        32 => Err(String::from_utf8(out).unwrap()),
        _ => panic!("K adapter status {result}"),
    }
}
