pub(crate) extern crate viewport_abi as k;

pub fn flags(bits: &[bool]) -> u32 {
    bits.iter().enumerate().fold(0, |word, (i,b)| word | ((*b as u32)<<i))
}

fn flat(op:u32,flags:u32,id:u32,s:&str,x:&str,m:&[u32])->Result<String,String>{
    let mut status = [0u32];
    let mut bytes = vec![0; s.len().saturating_add(x.len()).saturating_add(8192).min(u32::MAX as usize)];
    loop {
        let n=k::web_viewport_emit(op,flags,id,s.as_bytes(),x.as_bytes(),m,&mut status,&mut bytes).unwrap();
        if n==-1 {
            bytes.resize(grow(bytes.len()).expect("ABI output exhausted"),0);
            continue;
        }
        assert!(n>=0,"viewport op={op} flags={flags} id={id} error={n}");
        bytes.truncate(n as usize);
        let text=String::from_utf8(bytes).unwrap();
        break match status[0] {
            0=>Ok(text), 5=>Err(text), _=>panic!("invalid viewport result")
        }
    }
}

pub fn emit(op:u32, flags:u32, id:u32, s:&str, x:&str, m:&[u32], oracle:impl FnOnce()->Result<String,String>) -> Result<String,String> {
    emit_mapped(op,flags,id,s,x,m,&[],oracle)
}

pub fn emit_mapped(op:u32, flags:u32, id:u32, s:&str, x:&str, m:&[u32], ranges:&[(usize,usize)], oracle:impl FnOnce()->Result<String,String>) -> Result<String,String> {
    let wide=(8..=14).contains(&op) &&
        (s.len().saturating_add(x.len())>=1024*1024 || m.len()>=6*65536);
    let answer=if wide {segmented(op,flags,id,s,x,m,ranges,65536)}
        else {flat(op,flags,id,s,x,m)};
    // TRACE
    if let Ok(file)=std::env::var("VP_CALLS") {
        use std::io::Write;
        let mut f=std::fs::OpenOptions::new().create(true).append(true).open(file).unwrap();
        f.write_all(format!("{}\t{op}\n",std::thread::current().name().unwrap_or("-")).as_bytes()).unwrap();
    }
    answer
}
