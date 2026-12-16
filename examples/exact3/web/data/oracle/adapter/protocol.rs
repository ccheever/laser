    let mut offset=[0];
    let mut text=vec![0;output.stdout.len().max(64)];
    let status=k::web_data_rust_specialize(&output.stdout,output.status.success(),sent.is_ok(),&mut text,&mut offset).unwrap();
    if status==1 {return Err(protocol("missing response line"))}
    let at=offset[0] as usize;
    let line=&output.stdout[..at-1];
    match status {
        0=>{},
        2=>{
            let mut decoded=vec![0;line.len()];
            let mut fields=[0;6];
            match k::web_data_refusal(line,&mut text,&mut decoded,&mut fields).unwrap(){
                0=>{
                    let string=|i:usize| {
                        let start=fields[i] as usize;
                        String::from_utf8(decoded[start..start+fields[i+1] as usize].to_vec()).unwrap()
                    };
                    return Err(Refusal{id:string(0),detail:string(2),source:(fields[4]!=u32::MAX).then(||string(4))})
                }
                2=>return Err(protocol(serde_json::from_slice::<Refusal>(line).unwrap_err())),
                _=>unreachable!("a decoded string cannot exceed the input line")
            }
        },
        3=>return Err(protocol(sent.unwrap_err())),
        4=>return Err(protocol(serde_json::from_slice::<String>(line).unwrap_err())),
        5=>return Err(protocol("invalid artifact digest")),
        _=>return Err(protocol("invalid response"))
    }
    text.truncate(64);
    let digest=String::from_utf8(text).unwrap();
    let bytes=&output.stdout[at..];
