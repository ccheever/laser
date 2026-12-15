    use std::os::unix::ffi::OsStrExt;
    let mut input=limit.as_secs().to_le_bytes().to_vec();
    input.extend((limit.subsec_nanos() as u64).to_le_bytes());
    let mut state=[0u64;48];
    let mut bytes=vec![0u8;65536];
    let mut start=Instant::now();
    let mut pending=Vec::new();
    let mut op=k::ffi::lo_process_step(0,3,&input,&mut state,&mut bytes,&[]).unwrap();
    while op!=0 {
        let s=&state;
        let mut r=[s[1],0,0,s[2],s[3],0];
        let path=directory.join(std::ffi::OsStr::from_bytes(&bytes[s[7] as usize..][..s[8] as usize]));
        let pid=s[5] as i32;
        let mut payload=Vec::new();
        match s[4] {
            60 => match std::fs::read_dir(directory) {
                Ok(items)=>for item in items.flatten() {
                    let name=item.file_name();
                    payload.extend((name.len() as u32).to_le_bytes());
                    payload.extend(name.as_bytes());
                }
                Err(_)=>r[2]=1,
            },
            61=>match std::fs::read(path) {Ok(data)=>payload=data,Err(_)=>r[2]=1},
            62=>start=Instant::now(),
            63|66=>{
                assert!(pid>0);
                let sig=if s[4]==63 {0} else {libc::SIGKILL};
                r[2]=(unsafe {libc::kill(-pid,sig)}!=0) as u64;
            }
            64=>match run_ps(&["-ww","-o","lstart=,args=","-p",&pid.to_string()]) {
                Some(out)=>payload=out.stdout,
                None=>r[2]=1,
            },
            65|68=>r[1]=start.elapsed().as_nanos() as u64,
            67=>r[2]=std::fs::remove_file(path).is_err() as u64,
            69=>std::thread::sleep(Duration::from_millis(s[6])),
            70|71=>{
                let need=s[6] as usize;
                if bytes.try_reserve(need-bytes.len()).is_err() {r[2]=1;}
                else {
                    bytes.resize(need,0);
                    if s[4]==70 {payload=std::mem::take(&mut pending);}
                }
            }
            _=>unreachable!(),
        }
        r[5]=payload.len() as u64;
        if r[5]<=s[10] {
            bytes[s[9] as usize..][..payload.len()].copy_from_slice(&payload);
        }
        if matches!(s[4],60|61|64) {pending=payload;}
        op=k::ffi::lo_process_step(1,3,&input,&mut state,&mut bytes,&r).unwrap();
    }
    match state[15] {
        0=>Ok(()),
        68=>Err(String::from_utf8(bytes[state[9] as usize..][..state[12] as usize].to_vec()).unwrap()),
        _=>Err("cleanup-failed: group storage exhausted".into()),
    }
