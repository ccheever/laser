
fn read_ios_reply(from:&mut impl std::io::BufRead,line:&mut Vec<u8>)->std::io::Result<usize>{
    use std::io;
    let start=line.len();
    let mut dst=vec![0;8192];
    loop {
        let chunk=from.fill_buf();
        let (status,bytes)=match &chunk {
            Ok(s)=>(0,&s[..]),
            Err(e) if e.kind()==ErrorKind::Interrupted=>(1,&[][..]),
            Err(_)=>(2,&[][..])
        };
        let action=k::ios_receive(line.len() as u64,status,bytes,&mut dst).unwrap();
        let count=action as u32 as usize;
        match action>>32 {
            0|1=>{
                line.extend_from_slice(&dst[..count]);
                from.consume(count);
                if action>>32==1 {return Ok(line.len()-start)}
            }
            2=>return Err(io::Error::new(ErrorKind::InvalidData,"Host reply exceeds 16 MiB.")),
            3=>continue,
            4=>return Err(chunk.unwrap_err()),
            5=>dst.resize(count,0),
            _=>unreachable!()
        }
    }
}
