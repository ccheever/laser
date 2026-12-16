fn check(entry:&Path)->io::Result<Option<String>> {
    let key=entry.file_name().unwrap().as_encoded_bytes();
    let (mut record,mut sha)=(Vec::new(),String::new());
    let (mut rs,mut ds)=(0,0);
    let mut saved=None;
    let mut error=|e:io::Error| {
        let tag=if e.kind()==io::ErrorKind::NotFound {2} else {3};
        saved=Some(e);
        tag
    };
    loop {
        match at_bridge::at_store_check(key,rs,ds,&record,sha.as_bytes()).unwrap() {
            0=>return Ok(None),
            1=>rs=match fs::read(entry.join(CHECKSUM)) {
                Ok(data)=>{record=data;1},Err(e)=>error(e),
            },
            2=>ds=match digest(&entry.join(ARCHIVE)) {
                Ok(text)=>{sha=text;1},Err(e)=>error(e),
            },
            3=>return Ok(Some(sha)),
            4=>return Err(saved.unwrap()),
            _=>unreachable!(),
        }
    }
}

fn digest(path:&Path)->io::Result<String> {
    let mut state=[0;11];
    let (mut tail,mut out)=([0;64],[0;64]);
    let mut update=|op,part:&[u8]|at_bridge::at_store_digest(op,part,&mut state,&mut tail,&mut out).unwrap();
    let mut file=None;
    let mut buffer=Vec::new();
    let mut width=[0];
    let (mut step,mut count)=(0,0);
    loop {
        step=at_bridge::at_store_stream(step,count,&mut width).unwrap();
        match step {
            0=>break,
            1=>{file=Some(File::open(path)?);buffer.resize(width[0] as usize,0);}
            2=>assert_eq!(update(0,&[]),1),
            3=>count=file.as_mut().unwrap().read(&mut buffer)? as u32,
            4=>assert_eq!(update(1,&buffer[..count as usize]),1),
            5=>assert_eq!(update(2,&[]),2),
            _=>unreachable!(),
        }
    }
    Ok(String::from_utf8(out.to_vec()).unwrap())
}

fn entry_key(name:&std::ffi::OsStr)->bool {
    at_bridge::at_store_entry_key(name.as_encoded_bytes()).unwrap()
}

fn build_lock(root:&Path,key:&str)->PathBuf {
    use std::os::unix::ffi::OsStringExt;
    let mut out=Vec::new();
    loop {
        let n=at_bridge::at_store_build_lock(root.as_os_str().as_encoded_bytes(),key.as_bytes(),&mut out).unwrap();
        if n<0 { out.resize((-n) as usize,0);continue; }
        assert_eq!(n as usize,out.len());
        return std::ffi::OsString::from_vec(out).into()
    }
}
