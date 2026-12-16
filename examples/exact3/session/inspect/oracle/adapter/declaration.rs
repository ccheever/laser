    let mut found=k::SesInspection::default();
    for (id,at) in table.node_locations(){
        found=k::ses_inspect_declaration(found,id,site.declaration.is_some(),site.declaration.unwrap_or_default(),
            file.as_bytes(),at.path.as_bytes(),site.source.start,site.source.end,at.range[0],at.range[1],
            definition.map_or(0,|d|1+u64::from(d.0)),map.node_component(id as usize).map_or(0,|d|1+u64::from(d.0))).unwrap();
    }
    let id=found.id;
    let at=match found.matches{
        1=>table.get(0,id).ok_or_else(changed)?,
        2=>return Err(failure(inspect_string(|dst|k::ses_inspect_failure(2,b"",dst)))),
        _=>return Err(changed()),
    };
