    let mut text=vec![];
    let mut files=vec![];
    for name in names.split('\0').filter(|n|!n.is_empty()) {
        let file=root.join(name);
        if file.is_file() {
            let bytes=std::fs::read(file).map_err(|e|e.to_string())?;
            files.push((text.len() as u64)<<32|bytes.len() as u64);
            text.extend(bytes);
        } else {
            files.push(u64::MAX);
        }
    }
    let mut data=vec![0;diff.len()+names.len()+text.len()];
    let mut scratch=vec![0;data.len()+8];
    let mut hex=[0;64];
    let n=lo_port::binding::ffi::lo_dispatch_source(diff.as_bytes(),names.as_bytes(),&text,&files,
        &mut data,&mut scratch,&mut hex).unwrap();
    assert!(n<=scratch.len() as u64);
    lo_port::hit("source");
    Ok(String::from_utf8(hex.to_vec()).unwrap())
