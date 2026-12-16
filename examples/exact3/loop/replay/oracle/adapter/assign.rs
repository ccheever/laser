    let hosts=audit_hosts().map(|host|(host,commands_for(units,host)));
    let scheduled:Vec<_>=hosts.iter().enumerate().flat_map(|(i,(_,c))|c.iter().map(move|c|(i,c))).collect();
    let (keys,ids)=identities(scheduled.iter().map(|(_,c)|identity(c.command.as_str(),unit_for(units,c))));
    let n=scheduled.len();
    let mut readings=vec![0;n];
    let mut missing=vec![0;n];
    let count=super::abi::lo_replay_assign(&timings.bytes,&timings.rows,&timings.slots,
        &keys,&ids,&mut vec![0;3*n],&mut readings,&mut missing).unwrap();
    assert_ne!(count,u32::MAX);
    for &position in &missing[..count as usize] {
        let (_,scheduled)=scheduled[position as usize];
        let unit=unit_for(units,scheduled);
        let (command,build_prepare)=identity(scheduled.command.as_str(),unit);
        let line=provisional(command,build_prepare,unit);
        refusals.push(Refusal {
            file:unit.and_then(|u|u.source.as_deref()).unwrap_or(file),
            reason:"missing hourly reading; append the printed line".into(),
            append:Some(AppendLine {file:file.into(),line}),
        });
    }
