pub(crate) fn write_tx(size:usize, mut call: impl FnMut(&mut[u8])->Result<i64,transaction_k::LaserError>)->Result<String,i64>{
    let mut dst=vec![0;size+4096];
    loop{
        let n=call(&mut dst).unwrap();
        if n==-1{dst.resize(dst.len()*2,0);continue}
        if n<0{return Err(n)}
        dst.truncate(n as usize);
        return Ok(String::from_utf8(dst).unwrap())
    }
}
pub(crate) fn pairs_tx(map:&std::collections::BTreeMap<String,String>)->(Vec<u8>,Vec<u32>){
    let (mut bytes,mut rows)=(Vec::new(),Vec::new());
    for (key,value) in map{
        for s in [key,value]{
            rows.extend([bytes.len() as u32,s.len() as u32]);
            bytes.extend_from_slice(s.as_bytes());
        }
    }
    (bytes,rows)
}
