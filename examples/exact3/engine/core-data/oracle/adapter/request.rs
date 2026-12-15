fn cd_request(
    plan: &Plan,
    i: usize,
    args: &[Value],
    account_key: Option<&str>,
) -> Option<[u8; 32]> {
    let row = plan.resources.get(i)?;
    let fetch = plan.fetch_named(plan.str(row.source))?;
    let (types, fields, mut names) = crate::cd_tables(plan);
    let mut add = |s: &str| {
        let pos = u32::try_from(names.len()).unwrap();
        crate::cd_text(&mut names, s);
        pos
    };
    let declaration = [
        row.source,
        fetch.method,
        fetch.url,
        fetch.origin,
        fetch.body,
        fetch.document,
        fetch.pointer,
    ]
    .map(|s| add(plan.str(s)));
    let params: Vec<_> = plan
        .fetch_parts(fetch.params)
        .flat_map(|(a, b)| [add(a), add(b)])
        .collect();
    let headers: Vec<_> = plan
        .fetch_parts(fetch.headers)
        .flat_map(|(a, b)| [add(a), add(b)])
        .collect();
    let mut roots: Vec<_> = plan.sources[fetch.source.0 as usize]
        .params
        .iter()
        .map(|p| plan.source_params[p.0 as usize].ty.0)
        .collect();
    roots.push(row.ty.0);
    let arguments = Value::list(args.to_vec()).to_bytes();
    let account = account_key.unwrap_or_default().as_bytes();
    let mut printed = vec![0; 64 * (types.len() + fields.len() + roots.len()) + names.len() + 32];
    let mut wire = vec![0; printed.len() + names.len() + arguments.len() + account.len() + 64];
    let mut key = [0; 32];
    crate::k::cd_request_key(
        &names,
        &declaration,
        &params,
        &headers,
        &types,
        &fields,
        &roots,
        &arguments,
        account,
        &mut printed,
        &mut wire,
        &mut key,
    )
    .unwrap()
    .then_some(key)
}
