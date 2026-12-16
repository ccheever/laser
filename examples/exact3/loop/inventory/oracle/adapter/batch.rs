        let mut result=[0;2];
        let tag=crate::inventory::lo_inventory_blob(rest,input.oid.as_bytes(),&mut result).unwrap();
        match tag {
            0=>(),
            1=>return Err("truncated blob header".into()),
            2=>return Err(if result[1]==0 {
                format!("incomplete utf-8 byte sequence from index {}",result[0])
            } else {
                format!("invalid utf-8 sequence of {} bytes from index {}",result[1],result[0])
            }),
            3=>return Err("missing blob length".into()),
            4=>return Err("invalid blob length".into()),
            5=>return Err("invalid blob batch response".into()),
            _=>panic!("invalid batch status"),
        }
        let end=result[0] as usize-1;
        let length=result[1] as usize;
