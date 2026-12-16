fn split_pairs<'a>(pairs:impl Iterator<Item=(&'a str,&'a str)>)->(Vec<u8>,Vec<u32>) {
    let mut store=vec![];
    let mut rows=vec![];
    for (a,b) in pairs {
        for s in [a,b] {
            rows.extend([u32::try_from(store.len()).unwrap(),u32::try_from(s.len()).unwrap()]);
            store.extend_from_slice(s.as_bytes());
        }
    }
    (store,rows)
}

fn split_growth(current:usize)->Result<usize,String> {
    let next=current.saturating_mul(2).min(u32::MAX as usize);
    if next<=current {return Err("split size".into())}
    Ok(next)
}

fn split_write(cap:usize,mut f:impl FnMut(&mut [u8])->Result<i64,split_k::LaserError>)->Result<String,String> {
    let mut bytes=vec![0;cap.clamp(64,u32::MAX as usize)];
    loop {
        match f(&mut bytes).map_err(|e|format!("{e:?}"))? {
            -1=>bytes.resize(split_growth(bytes.len())?,0),
            n if n<0=>return Err(format!("split error {n}")),
            n=>{
                bytes.truncate(n as usize);
                return String::from_utf8(bytes).map_err(|e|e.to_string())
            }
        }
    }
}
