    let strings=[cfg.domain.as_str(),&cfg.channel,&cfg.origin,&cfg.root_text,&cfg.target,cfg.embedded_bundle_id.as_deref().unwrap_or("")];
    let (data,ends)=crate::output::pack(strings.into_iter().chain(cfg.grants.iter().chain(&cfg.linked_capabilities).map(String::as_str)));
    let numbers=[cfg.root_version,cfg.targets_seq_floor,cfg.time_floor,cfg.runtime_abi.into(),cfg.plan_format.into(),cfg.schema_version.into(),cfg.min_schema_version.unwrap_or(0).into()];
    let flags=cfg.min_schema_version.is_some() as u32|((cfg.embedded_bundle_id.is_some() as u32)<<1);
    let canonical=crate::output::bytes(|dst|web_output_k::web_output_config(&data,&ends,&numbers,cfg.grants.len().try_into().unwrap(),flags,dst));
