fn k_owner(raw:&[u8])->std::result::Result<BuilderIdentity,String> {
    let mut d=vec![0;raw.len().saturating_add(160).min(u32::MAX as usize)];
    let mut pid=[0];
    let code=k::at_prebuilt_decode_holder(raw,&mut d,&mut pid).map_err(|e|format!("{e:?}"))?;
    if code==u64::MAX {return Err("builder identity exceeds a K slice".into())}
    d.truncate(code as u32 as usize);
    let process=String::from_utf8(d).unwrap();
    if code>>32!=0 {Err(process)} else {Ok(BuilderIdentity{pid:pid[0],process})}
}
fn k_record(pid:u32,process:&str)->std::result::Result<Vec<u8>,String>{
    let mut bytes=vec![0;process.len().saturating_add(64).min(u32::MAX as usize)];
    loop {
        let n=k::at_prebuilt_holder(pid,process.as_bytes(),&mut bytes).map_err(|e|format!("{e:?}"))?;
        if n>=0 {bytes.truncate(n as usize);return Ok(bytes)}
        if bytes.len()==u32::MAX as usize {return Err("builder identity exceeds a K slice".into())}
        bytes.resize((2*bytes.len()).min(u32::MAX as usize),0);
    }
}
