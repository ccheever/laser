pub(crate) fn appended(previous:&str,text:&str,file:&str)->Vec<String>{
    let mut suffix=[0;2];
    let line=super::abi::lo_replay_prefix(previous.as_bytes(),text.as_bytes(),&mut suffix).unwrap();
    if line!=0{
        return vec![format!("restore base timing line {line}; retain every existing line as a prefix")];
    }
    collect_conflicts(previous,"","",text,file,false)
}

pub(crate) fn concurrent_conflicts(base:&str,main:&str,submitted:&str,output:&str,file:&str)->Vec<String>{
    collect_conflicts(base,main,submitted,output,file,true)
}

fn collect_conflicts(base:&str,main:&str,submitted:&str,output:&str,file:&str,concurrent:bool)->Vec<String>{
    let mut bytes=vec![0;main.len()+submitted.len()+output.len()];
    let mut size=16;
    loop {
        let mut failures=vec![0;3*size];
        let n=super::abi::lo_replay_conflicts(base.as_bytes(),main.as_bytes(),submitted.as_bytes(),
            output.as_bytes(),concurrent,&mut bytes,&mut vec![0;5*size],&mut vec![0;3*size],
            &mut failures).unwrap();
        if n!=u32::MAX {
            return failures.chunks_exact(3).take(n as usize).map(|row|{
                let (prev,n,word)=(row[0],row[1],row[2]);
                let at=(word>>32) as usize;
                let command=std::str::from_utf8(&bytes[at..at+word as u32 as usize]).unwrap();
                format!("{file}:{prev} and {file}:{n}: append one reading of each evidence kind for an identity ({command:?})")
            }).collect();
        }
        let next=(size*2).min(u32::MAX as usize/5);
        assert!(next>size);
        size=next;
    }
}
