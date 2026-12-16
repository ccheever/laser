    let instance = site.instance.as_ref();
    let caller = instance.and_then(|i| i.file.as_deref());
    let request = k::SesInspectMount {
        component: instance.and_then(|i| plan.component_uses.get(i.use_id as usize))
            .map_or(0, |usage| 1 + u64::from(usage.def.0)),
        start: site.source.start,
        end: site.source.end,
        declared: site.declaration.is_some().into(),
        ordinal: site.declaration.unwrap_or_default(),
        instance: instance.is_some().into(),
        use_id: instance.map_or(0, |i| i.use_id),
        named: caller.is_some().into(),
        left: instance.map_or(0, |i| i.source.start),
        right: instance.map_or(0, |i| i.source.end),
        verify: verify.into(),
        published: site.contract_revision.is_some().into(),
    };
    let owners: Vec<_> = (0..plan.nodes.len())
        .map(|id| map.node_component(id).map_or(0, |d| 1 + u64::from(d.0))).collect();
    let mut index = vec![0; 1 + table.len() / 37];
    let mut places = [0; 16];
    let id = k::ses_inspect_mount(&table, &bytes, file.as_bytes(),
        site.contract_revision.as_deref().unwrap_or_default().as_bytes(),
        caller.unwrap_or_default().as_bytes(), &request, &owners, &mut index, &mut places).unwrap();
    if id < 0 {
        return Err(match id {
            -22 | -21 | -20 => failure(parts::text([&file],|slot,dst|
                k::ses_inspect_failure((-20 - id) as u32, &slot[0], dst))),
            _ => failure(parts::text([&file],|slot,dst| k::cli_loc_error(id, dst))),
        });
    }
    let location = |row: &[u32]| {
        let path = &table[row[0] as usize..][..row[1] as usize];
        place(std::str::from_utf8(path).unwrap(), row[2..4].try_into().unwrap(), row[4..8].try_into().unwrap())
    };
    Ok(MountedDeclaration {
        id: id as usize,
        place: location(&places),
        instance: instance.map(|_| location(&places[8..])),
        map,
        plan_bytes: bytes,
    })
}
