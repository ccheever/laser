    let mut spans=[0;8];
    let field=|i:usize,range:&[u32]| &line[range[i] as usize..range[i+1] as usize];
    let form=k::ios_response(line,&mut spans).unwrap();
    let decoded=(||->serde_json::Result<Option<CallResponse>>{
        Ok(match form {
            1=>Some(CallResponse::Batch {
                seq:serde_json::from_slice(field(0,&spans))?,
                at:serde_json::from_slice(field(2,&spans))?,
                batch:serde_json::from_slice(field(4,&spans))?
            }),
            2=>Some(CallResponse::Rejected{
                error:serde_json::from_slice(field(6,&spans))?,
                _at:if spans[3]==0 {None} else {serde_json::from_slice(field(2,&spans))?}
            }),
            _=>None
        })
    })();
    if let Ok(Some(answer))=decoded {return Ok(answer)}
    // Delegate legacy sequence payloads and serde's exact error messages.
    match serde_json::from_slice(line) {
        Ok(response) if form==3=>Ok(response),
        Ok(_)=>panic!("unhandled response encoding"),
        Err(error)=>Err(std::io::Error::new(std::io::ErrorKind::InvalidData,
                format!("invalid app-call response for {name}: {error}")))
    }
