fn template(
    parts: &mut [TemplatePart],
    span: Span,
    tokens: &[(String, String)],
    job: &mut MotionTree,
    id: u32,
) {
    let table = cl_ffi::pairs(tokens.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    let data = cl_ffi::pairs(parts.iter().map(|p| match p {
        TemplatePart::Text(t) => ("t", t.as_str()),
        TemplatePart::Expr(_) => ("e", ""),
    }));
    let mut rows = vec![0; 3 * parts.len()];
    let mut site = vec![0; 1 + tokens.len()];
    let mut used = vec![0; tokens.len()];
    let mut dst = vec![0; data.len()];
    let n = loop {
        let n =
            cl_ffi::cl_motion_template(&data, &table, &mut rows, &mut site, &mut used, &mut dst)
                .unwrap();
        if n != u32::MAX {
            break n;
        }
        dst.resize(2 * dst.len() + 1, 0);
    };
    for (r, p) in rows.chunks_exact(3).zip(parts) {
        match (r[0], p) {
            (0, _) => {}
            (1, TemplatePart::Text(s)) => {
                *s = String::from_utf8(dst[r[1] as usize..r[2] as usize].to_vec()).unwrap()
            }
            (2, TemplatePart::Expr(e)) => motion_visit(e, tokens, job, id),
            _ => unreachable!(),
        }
    }
    if n != 0 {
        let all = used[..n as usize]
            .iter()
            .map(|&i| {
                let pair = &table[i as usize..];
                let n = u32::from_le_bytes(pair[..4].try_into().unwrap()) as usize;
                String::from_utf8(pair[8..8 + n].to_vec()).unwrap()
            })
            .collect();
        job.site(id, span, all);
    }
}
