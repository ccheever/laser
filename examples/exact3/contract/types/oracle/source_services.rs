pub(crate) fn record_source(
    ct: &mut ComponentTypes,
    source: &str,
    params: Vec<Ty>,
    result: Ty,
    span: Span,
) -> Result<(), TypeError> {
    use ct_ffi::ffi as k;
    let n = |v: usize| u32::try_from(v).unwrap();
    let count = n(params.len());
    let old = ct.sources.get(source);
    let prior = old.map_or(0, |(p, _)| n(p.len()));
    let runner = k::plan_runner_owned_source(source.as_bytes()).unwrap();
    let mut op = k::ct_source_begin(
        source.as_bytes(),
        runner as u32,
        old.is_some() as u32,
        count,
        prior,
    )
    .unwrap();
    let mut unified = Vec::new();
    let mut answer = None;
    loop {
        let i = unified.len();
        match op {
            1 => {
                let row = match answer {
                    Some(ret) => (unified, ret),
                    None => (params, result),
                };
                ct.sources.insert(source.to_owned(), row);
                return Ok(());
            }
            2 => return Ok(()),
            3..=5 => {
                let (last, ret) = old.unwrap();
                let (index, here, there) = match op {
                    3 => (count, String::new(), String::new()),
                    4 => (n(i), params[i].to_string(), last[i].to_string()),
                    _ => (0, result.to_string(), ret.to_string()),
                };
                let mut buf = vec![0; 128 + source.len() + here.len() + there.len()];
                let size = k::ct_source_error(
                    op,
                    index,
                    prior,
                    source.as_bytes(),
                    here.as_bytes(),
                    there.as_bytes(),
                    &mut buf,
                )
                .unwrap() as usize;
                assert!(size > 0 && size <= buf.len());
                buf.truncate(size);
                return err(
                    "type-source-signature",
                    String::from_utf8(buf).unwrap(),
                    span,
                );
            }
            6 => {
                let ty = old.unwrap().0[i].unify(&params[i]);
                op = k::ct_source_reply(count, n(i), ty.is_some() as u32).unwrap();
                if let Some(t) = ty {
                    unified.push(t);
                }
            }
            7 => {
                answer = old.unwrap().1.unify(&result);
                op = k::ct_source_reply(count, count, answer.is_some() as u32).unwrap();
            }
            _ => panic!("invalid signature service"),
        }
    }
}
