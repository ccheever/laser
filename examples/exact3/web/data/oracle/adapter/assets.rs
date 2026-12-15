    let mut bytes=Vec::new();
    let mut lengths=Vec::new();
    for (js,_) in &modules {
        lengths.push(js.len() as u32);
        bytes.extend(js.as_bytes());
    }
    let mut digest=[0;12];
    let n=k::web_data_prepare(&bytes,&lengths,grouped,&mut digest).unwrap();
    if n!=12 {return Err("module group exceeds byte capacity".into())}
    let path=|index:usize|{
        let mut dst=vec![0;40];
        let n=k::web_data_asset_path(&digest,grouped,index as u32,&mut dst).unwrap();
        finish(dst,n)
    };
