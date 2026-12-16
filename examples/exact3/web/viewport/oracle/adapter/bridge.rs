pub(crate) extern crate viewport_abi as k;

pub fn flags(bits: &[bool]) -> u32 {
    bits.iter().enumerate().fold(0, |word, (i,b)| word | ((*b as u32)<<i))
}

// None means the write needs a segmented result. Domain errors are
// complete answers and must reach the caller without a second attempt.
fn contiguous(op:u32,flags:u32,id:u32,s:&str,x:&str,m:&[u32],limit:usize)->Option<Result<String,String>>{
    if s.len()>limit || x.len()>limit || m.len()>limit {return None}
    let mut status = [0u32];
    let mut bytes = vec![0; s.len().saturating_add(x.len()).saturating_add(8192).min(limit)];
    loop {
        let n=k::web_viewport_emit(op,flags,id,s.as_bytes(),x.as_bytes(),m,&mut status,&mut bytes).unwrap();
        if n==-1 {
            if bytes.len()==limit {return None}
            bytes.resize(grow(bytes.len())?.min(limit),0);
            continue;
        }
        assert!(n>=0,"viewport op={op} flags={flags} id={id} error={n}");
        bytes.truncate(n as usize);
        let text=String::from_utf8(bytes).unwrap();
        break Some(match status[0] {
            0=>Ok(text), 5=>Err(text), _=>panic!("invalid viewport result")
        })
    }
}

// Used by non-topology operations and by the bounded watch-list draft.
fn flat(op:u32,flags:u32,id:u32,s:&str,x:&str,m:&[u32])->Result<String,String>{
    contiguous(op,flags,id,s,x,m,u32::MAX as usize).expect("single-slice viewport operation")
}

fn topology(op:u32,flags:u32,id:u32,s:&str,x:&str,m:&[u32],ranges:&[(usize,usize)],limit:usize)->Result<String,String>{
    if s.len().saturating_add(x.len())<1024*1024 && m.len()<6*65536 {
        if let Some(answer)=contiguous(op,flags,id,s,x,m,limit) {return answer}
    }
    segmented(op,flags,id,s,x,m,ranges,65536)
}

pub fn emit(op:u32, flags:u32, id:u32, s:&str, x:&str, m:&[u32], oracle:impl FnOnce()->Result<String,String>) -> Result<String,String> {
    emit_mapped(op,flags,id,s,x,m,&[],oracle)
}

pub fn emit_mapped(op:u32, flags:u32, id:u32, s:&str, x:&str, m:&[u32], ranges:&[(usize,usize)], oracle:impl FnOnce()->Result<String,String>) -> Result<String,String> {
    let answer=if (8..=14).contains(&op) {
        topology(op,flags,id,s,x,m,ranges,u32::MAX as usize)
    } else {
        flat(op,flags,id,s,x,m)
    };
    // TRACE
    if let Ok(file)=std::env::var("VP_CALLS") {
        use std::io::Write;
        let mut f=std::fs::OpenOptions::new().create(true).append(true).open(file).unwrap();
        f.write_all(format!("{}\t{op}\n",std::thread::current().name().unwrap_or("-")).as_bytes()).unwrap();
    }
    answer
}
