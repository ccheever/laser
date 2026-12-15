fn machine_root(mac:bool, mut read:impl FnMut(&str)->Option<std::ffi::OsString>)->Result<(PathBuf,u64)> {
    use std::os::unix::ffi::OsStringExt;
    let mut job=[0u64;20];
    job[0]=1;
    let mut out=vec![0u8;32];
    let mut done=Vec::<u64>::new();
    let mut values:[Vec<u8>;3]=Default::default();
    loop {
        let n=at_bridge::at_store_machine(mac,&values[0],&values[1],&values[2],&done,&mut job,&mut out).unwrap();
        if n<0 {out.resize((-n) as usize,0);continue;}
        assert!(n>0);
        let data=&out[..n as usize];
        match job[11] {
            24=>{
                let value=read(std::str::from_utf8(data).unwrap());
                let id=job[12] as usize-1;
                values[id]=value.as_ref().map_or_else(Vec::new,|v|v.as_encoded_bytes().to_vec());
                done=job[9..13].to_vec();
                done.extend([value.is_some() as u64,0,0,values[id].len() as u64]);
            }
            0=>return match data[0] {
                0=>Ok((std::ffi::OsString::from_vec(data[1..].to_vec()).into(),job[18])),
                4=>Err(String::from_utf8(data[1..].to_vec()).unwrap().into()),
                _=>unreachable!(),
            },
            _=>unreachable!(),
        }
    }
}
