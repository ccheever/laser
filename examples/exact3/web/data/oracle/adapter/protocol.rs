    let mut offset=[0];
    let mut text=vec![0;output.stdout.len().max(64)];
    let status=k::web_data_rust_specialize(&output.stdout,output.status.success(),sent.is_ok(),&mut text,&mut offset).unwrap();
    if status==1 {return Err(protocol("missing response line"))}
    let at=offset[0] as usize;
    let line=&output.stdout[..at-1];
    match status {
        0=>{},
        2=>return Err(serde_json::from_slice(line).map_err(protocol)?),
        3=>return Err(protocol(sent.unwrap_err())),
        4=>return Err(protocol(serde_json::from_slice::<String>(line).unwrap_err())),
        5=>return Err(protocol("invalid artifact digest")),
        _=>return Err(protocol("invalid response"))
    }
    text.truncate(64);
    let digest=String::from_utf8(text).unwrap();
    let bytes=&output.stdout[at..];
