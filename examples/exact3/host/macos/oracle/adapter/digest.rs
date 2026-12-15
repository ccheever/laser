    use std::io::Read;
    let mut input=fs::File::open(file).map_err(|e|format!("read {}: {e}",file.display()))?;
    let mut state=[0u32;75];
    let mut buffer=[0u8;8192];
    let mut answer=[0u8;64];
    loop {
        let n=match input.read(&mut buffer) {
            Ok(n)=>n,
            Err(e) if e.kind()==std::io::ErrorKind::Interrupted=>continue,
            Err(e)=>return Err(e.to_string()),
        };
        match crate::adapter::k::mac_digest_step(&buffer[..n],n==0,&mut state,&mut answer).unwrap() {
            1=>continue,
            2=>return Ok(String::from_utf8(answer.to_vec()).unwrap()),
            _=>panic!("invalid digest completion")
        }
    }
