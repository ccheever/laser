    let io_error = |message| error("contract-ts-driver", message, module.to_str());
    let mut names=Vec::new();
    let mut ends=Vec::with_capacity(plan.sources.len());
    for row in &plan.sources {
        names.extend_from_slice(plan.str(row.name).as_bytes());
        ends.push(u32::try_from(names.len()).unwrap());
    }
    let blocked:Vec<_>=plan.modules.iter().map(|m|m.source.0)
        .chain(plan.fetches.iter().map(|f|f.source.0)).collect();
    let dep=options.get(6);
    let mut request=vec![0;1024];
    loop {
        let n=crate::k_ts_request::cli_command_ts_request(
            parent(module).as_os_str().as_encoded_bytes(),types.as_bytes(),dep.unwrap_or_default().as_bytes(),
            &names,&ends,&blocked,dep.is_some(),options.has(16),options.has(32),&mut request).unwrap();
        if n>=0 {
            request.truncate(n as usize);
            break;
        }
        assert_eq!(n,-1);
        let next=request.len().saturating_mul(2).min(u32::MAX as usize);
        assert!(next>request.len());
        request.resize(next,0);
    }
