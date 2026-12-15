pub fn record_lease(
    path: &std::path::Path,
    holder: &str,
    device: Option<&str>,
) -> std::result::Result<(),String> {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_err(|e|e.to_string())?.as_secs();
    let mut d=vec![0;6*(holder.len()+device.unwrap_or("").len())+128];
    let n=device_ffi::at_record_lease(holder.as_bytes(),device.unwrap_or("").as_bytes(),device.is_some(),std::process::id(),now,&mut d).unwrap();
    fs::write(path,&d[..n as usize]).map_err(|e|e.to_string())
}

pub fn claim_lease(path:&std::path::Path, holder:&str) -> std::result::Result<fs::File,String> {
    let mut job=[0;18];
    let mut done=Vec::new();
    let mut file=None;
    let mut error=String::new();
    loop {
        assert_eq!(device_ffi::at_claim_lease(&mut job,&done).unwrap(),0);
        if job[8]!=0 {
            return if job[4]==0 {Ok(file.unwrap())} else {Err(error)};
        }
        done=job[9..13].to_vec();
        done.resize(8,0);
        let r=match job[2] {
            1=>fs::OpenOptions::new().write(true).create_new(true).open(path)
                .map(|f| {file=Some(f); done[6]=1;}).map_err(|e|e.to_string()),
            2=>{
                let held=fs::read(path);
                let bytes=held.as_deref().unwrap_or_default();
                let name=path.display().to_string();
                let mut buf=vec![0;bytes.len()+name.len()+error.len()+128];
                let n=device_ffi::at_lease_refusal(name.as_bytes(),error.as_bytes(),bytes,held.is_ok(),&mut buf).unwrap();
                error=String::from_utf8(buf[..n as usize].to_vec()).unwrap();
                Ok(())
            }
            3=>record_lease(path,holder,None),
            4=>fs::remove_file(path).map_err(|e|e.to_string()),
            5=>Ok(drop(file.take())),
            _=>unreachable!()
        };
        if let Err(e)=r {
            done[5]=1;
            if job[4]==0 {error=e;}
        }
    }
}
