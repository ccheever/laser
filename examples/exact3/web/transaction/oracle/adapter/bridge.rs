// Generated K bindings use u32 for every native and wasm32 slice length.
pub(crate) const TX_LIMIT:&str="transaction exceeds K slice length";
pub(crate) fn tx_size(size:usize)->Result<usize,String>{
    u32::try_from(size).map_err(|_|TX_LIMIT.to_string())?;
    Ok(size.saturating_add(4096).min(u32::MAX as usize))
}
pub(crate) fn tx_grow(size:usize)->Result<usize,String>{
    let next=size.saturating_mul(2).min(u32::MAX as usize);
    if next<=size{return Err(TX_LIMIT.to_string())}
    Ok(next)
}
pub(crate) fn write_tx(size:usize, mut call: impl FnMut(&mut[u8])->Result<i64,transaction_k::LaserError>)->Result<String,i64>{
    let mut dst=vec![0;tx_size(size).map_err(|_|-1i64)?];
    loop{
        let n=call(&mut dst).unwrap();
        if n==-1{dst.resize(tx_grow(dst.len()).map_err(|_|-1i64)?,0);continue}
        if n<0{return Err(n)}
        dst.truncate(n as usize);
        return Ok(String::from_utf8(dst).unwrap())
    }
}
pub(crate) fn pairs_tx(map:&std::collections::BTreeMap<String,String>)->Result<(Vec<u8>,Vec<u32>),String>{
    let (mut bytes,mut rows)=(Vec::new(),Vec::new());
    if map.len()>u32::MAX as usize/4{return Err(TX_LIMIT.into())}
    for (key,value) in map{
        for s in [key,value]{
            let offset=u32::try_from(bytes.len()).map_err(|_|TX_LIMIT)?;
            let length=u32::try_from(s.len()).map_err(|_|TX_LIMIT)?;
            offset.checked_add(length).ok_or(TX_LIMIT)?;
            rows.extend([offset,length]);
            bytes.extend_from_slice(s.as_bytes());
        }
    }
    Ok((bytes,rows))
}
