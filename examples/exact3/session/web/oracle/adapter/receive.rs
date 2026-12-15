fn sw_receive(from: &mut impl std::io::BufRead, fields: &mut [u32;15]) -> std::io::Result<Option<serde_json::Value>> {
    use std::io::{Error, ErrorKind};
    let mut line=Vec::new();
    loop {
        let filled=from.fill_buf();
        let (chunk,status)=match &filled {
            Ok(data)=>(*data,0),
            Err(e) if e.kind()==ErrorKind::Interrupted=>(&[][..],1),
            Err(_)=>(&[][..],2),
        };
        let step=k::sw_chunk(line.len() as u64, chunk, status).unwrap();
        let n=step as u32 as usize;
        match step>>32 {
            0|1=>{
                line.extend_from_slice(&chunk[..n]);
                from.consume(n);
                if step>>32==1 {break;}
            }
            2=>return Err(Error::new(ErrorKind::InvalidData,"Host reply exceeds 16 MiB.")),
            3=>return Ok(None),
            4=>continue,
            5=>return Err(filled.unwrap_err()),
            _=>unreachable!()
        }
    }
    let valid=k::sw_fields(&line, fields).unwrap();
    let value=serde_json::from_slice(&line)?;
    if !valid {
        return Err(Error::new(ErrorKind::InvalidData,"Invalid web helper reply"));
    }
    Ok(Some(value))
}
