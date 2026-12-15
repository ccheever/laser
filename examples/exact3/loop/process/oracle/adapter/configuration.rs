    use std::os::unix::ffi::OsStrExt;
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
                let n=k::ffi::lo_process_includes(data,parent,s[9] as u32,&mut frames).unwrap();
                if n<0 {r[2]=(-n) as u64;frames.clear();} else {frames.truncate(n as usize);}
                Ok(frames)
            }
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
            }
            Err(e)=>{message=e.to_string();r[2]=1;}
        }
        op=k::ffi::lo_process_step(1,5,&input,&mut s,&mut bytes,&r).unwrap();
    }
    if s[15]==0 {
        return Ok(String::from_utf8(bytes[..s[12] as usize].to_vec()).unwrap());
    }
    let path=Path::new(std::ffi::OsStr::from_bytes(&bytes[s[24] as usize..][..s[25] as usize]));
    let cause=match s[15] {
        82=>message.as_str(),83=>"invalid TOML",84=>"include names a path, a list of paths or a list of tables with a path",
        _=>"configuration storage exhausted",
    };
    Err(format!("{}: {cause}; Cargo reads this configuration, so it must be a readable file",path.display()))
