    let source:Vec<_>=inputs.into_iter().collect();
    let mut data=vec![];
    let mut items=vec![];
    for input in &source {
        items.push(lend(&mut data,input.fingerprint.as_bytes()));
        items.push(lend(&mut data,input.oid.as_bytes()));
        items.push(input.bytes.get().is_some() as u64);
    }
    let mut slots=vec![0;2*source.len()+1];
    let mut indices=vec![0;source.len()];
    let mut list=vec![0;data.len()+source.len()];
    let result=crate::inventory::lo_inventory_pending(&data,&items,&mut slots,&mut indices,&mut list).unwrap();
    if result==u64::MAX {return Err("invalid pending inputs".into());}
    let pending:Vec<_>=indices[..(result>>32) as usize].iter().map(|&i|source[i as usize]).collect();
    let Some(first) = pending.first() else { return Ok(()) };
    let temporary = tempfile::tempdir().map_err(|e| e.to_string())?;
    let (names,output)=(temporary.path().join("names"),temporary.path().join("blobs"));
    fs::write(&names,&list[..result as u32 as usize]).map_err(|e|e.to_string())?;
    let mut argv=[0;128];
    let len=crate::inventory::lo_inventory_batch_argv(&mut argv).unwrap() as usize;
    let mut command:Vec<_>=std::str::from_utf8(&argv[..len]).unwrap().split('\0').collect();
    command.push(names.to_str().ok_or("non UTF-8 temporary path")?);
    command.push(output.to_str().ok_or("non UTF-8 temporary path")?);
    first.work.add(|c| c.git_subprocesses += 1);
    first.work.capture(&first.root,&command,&[],first.deadline)?;
