    use std::os::unix::ffi::OsStrExt;
    fn refusal(code:u64,path:&[u8],doc:&[u8],events:&[u32])->String {
        let mut dst=vec![0;256];
        loop {
            let n=k::ffi::lo_process_config_error(code,path,doc,events,&mut dst).unwrap() as usize;
            if n<=dst.len() {
                dst.truncate(n);
                return String::from_utf8(dst).unwrap();
            }
            dst.resize(n,0);
        }
    }
    let root=root.as_os_str().as_bytes();
    let home=home.map(|h|h.as_os_str().as_bytes()).unwrap_or_default();
    let mut input=(root.len() as u64).to_le_bytes().to_vec();
    input.extend((home.len() as u64).to_le_bytes());
    input.extend(root);
    input.extend(home);
    let mut s=[0u64;48];
    let mut bytes=vec![0;262144];
    let mut op=k::ffi::lo_process_step(0,5,&input,&mut s,&mut bytes,&[]).unwrap();
    let mut message=String::new();
    let mut pending=Vec::new();
    while op!=0 {
        let mut r=[s[1],0,0,s[2],s[3],0];
        let data=&bytes[s[7] as usize..][..s[8] as usize];
        let path=Path::new(std::ffi::OsStr::from_bytes(data));
        let response=match s[4] {
            80=>std::fs::metadata(path).map(|_|Vec::new()),
            81=>path.canonicalize().map(|p|p.as_os_str().as_bytes().to_vec()),
            82=>std::fs::read(path),
            83=>{
                let mut frames=vec![0;s[10] as usize];
                let parent=&bytes[s[24] as usize..][..s[25] as usize];
                let mut events=vec![0;16*(data.len()+2).min(1024)];
                let mut text=vec![0;data.len()];
                let n=loop {
                    let size=k::ffi::lo_process_includes(data,parent,s[9] as u32,
                        &mut frames,&mut events,&mut text).unwrap();
                    if size == -86 {events.resize(2*events.len(),0);continue;}
                    if size>frames.len() as i64 {frames.resize(size as usize,0);continue;}
                    break size;
                };
                if n<0 {
                    r[2]=(-n) as u64;
                    message=refusal(r[2],parent,data,&events);
                    frames.clear();
                } else {frames.truncate(n as usize);}
                Ok(frames)
            }
            86|88=>{
                let size=s[6] as usize;
                if bytes.try_reserve(size-bytes.len()).is_err() {r[2]=85;} else {bytes.resize(size,0);}
                Ok(Vec::new())
            }
            87=>Ok(std::mem::take(&mut pending)),
            89=>{
                let mut dst=vec![0;32];
                assert_eq!(digest_k::ffi::base_sha256(data,&mut dst).unwrap(),32);
                Ok(dst)
            }
            _=>unreachable!(),
        };
        match response {
            Ok(v)=>{
                r[5]=v.len() as u64;
                if r[5]<=s[10] { bytes[s[9] as usize..][..v.len()].copy_from_slice(&v); }
                if matches!(s[4],81..=83) { pending=v; }
            }
            Err(e)=>{
                r[2]=1;
                if s[4]==82 {message=refusal(82,&bytes[s[7] as usize..][..s[8] as usize],e.to_string().as_bytes(),&[]);}
            }
        }
        op=k::ffi::lo_process_step(1,5,&input,&mut s,&mut bytes,&r).unwrap();
    }
    if s[15]==0 {
        return Ok(String::from_utf8(bytes[..s[12] as usize].to_vec()).unwrap());
    }
    Err(match s[15] {
        82..=84=>message,
        _=>refusal(85,&[],&[],&[]),
    })
