        match st_k::st_envelope(bytes).unwrap(){
            1=>return Err(schema("this is not an authoring description")),
            2=>return Err(schema("the description's digest is not the hash of its bytes")),
            0=>{},
            _=>unreachable!(),
        }
        let (body,tail)=bytes.split_at(bytes.len()-8);
        let digest=u64::from_le_bytes(tail.try_into().unwrap());
