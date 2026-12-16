    let absent=u32::MAX;
    let bundle=dir.join(BUNDLE);
    let manifest=dir.join(MANIFEST);
    let mut rows=vec![(bundle.as_path(),built.bundle.as_bytes()),(manifest.as_path(),built.manifest.as_bytes())];
    let mut pin=|row| {
        let id=u32::try_from(rows.len()).unwrap();
        rows.push(row);
        id
    };
    let supplemental:Vec<_>=sidecars.iter().copied().map(&mut pin).collect();
    let declaration=declaration.map(&mut pin).unwrap_or(absent);
    let bytecode=built.bytecode.as_deref().map(|bytes|pin((bytecode.as_path(),bytes))).unwrap_or(absent);
    let payload=crate::k_ts::CliBuiltTs{bundle:0,manifest:1,bytecode};
    let mut ids=vec![0;rows.len()];
    let n=crate::k_ts::cli_command_ts_publish(payload,&supplemental,declaration,&mut ids).unwrap();
    assert_eq!(n as usize,ids.len());
    contract::publish_plan(output,plan,ids.into_iter().map(|id|{
        let (path,data)=rows[id as usize];
        (path,Some(data))
    }))
