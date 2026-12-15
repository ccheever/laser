    let op=request.op.as_str();
    let verb=st_k::st_verb(op.as_bytes()).unwrap();
    if verb!=0 {
