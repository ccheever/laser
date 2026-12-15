use crate::dt_ffi as k;

fn programs()->Vec<String>{
    let mut list=vec![];
    loop {
        let i=list.len().try_into().unwrap();
        let size=k::dt_gate_program(i,&mut []).unwrap();
        if size==0 {return list}
        let mut path=vec![0;size as usize];
        k::dt_gate_program(i,&mut path).unwrap();
        list.push(String::from_utf8(path).unwrap());
    }
}

fn mode(args:&[String])->Result<(bool,bool),String>{
    let first=args.first().map_or(&[][..],|s|s.as_bytes());
    match k::dt_gate_mode(args.len().try_into().unwrap(),first).unwrap() {
        0=>Ok((false,false)),1=>Ok((true,false)),2=>Ok((true,true)),
        _=>Err("usage: difftest gate [--record | --refresh]".into())
    }
}

fn digest(bytes:&[u8],newline:bool)->Vec<u8>{
    let mut data=vec![0;k::dt_gate_hash(bytes,newline,&mut []).unwrap() as usize];
    assert_eq!(k::dt_gate_hash(bytes,newline,&mut data).unwrap() as usize,data.len());
    data
}
fn hash(bytes:&[u8])->String {
    String::from_utf8(digest(bytes,false)).unwrap()
}

fn order(files:&[String])->Vec<u32>{
    let (names,ends)=crate::dt_pack(files);
    let mut ids=vec![0;files.len()];
    let n=k::dt_gate_order(names.as_bytes(),&ends,&mut ids).unwrap();
    ids.truncate(n as usize);
    ids
}

fn frame(name:&str,bytes:Option<&[u8]>,out:&mut Vec<u8>){
    let data=bytes.unwrap_or_default();
    let n=k::dt_gate_frame(name.as_bytes(),data,bytes.is_some(),&mut []).unwrap();
    let p=out.len();
    out.resize(p+n as usize,0);
    k::dt_gate_frame(name.as_bytes(),data,bytes.is_some(),&mut out[p..]).unwrap();
}

fn inputs()->Result<String,String>{
    fn walk(root:&Path,dir:&Path,files:&mut Vec<String>)->Result<(),String>{
        for entry in std::fs::read_dir(dir).map_err(|e|e.to_string())? {
            let path=entry.map_err(|e|e.to_string())?.path();
            if path.is_dir() {
                walk(root,&path,files)?;
            } else {
                files.push(path.strip_prefix(root).map_err(|e|e.to_string())?.to_string_lossy().into());
            }
        }
        Ok(())
    }
    let root=leanrun::project();
    let mut files=vec![];
    for i in 0.. {
        let size=k::dt_gate_input(i,&mut []).unwrap();
        if size==0 {break}
        let mut text=vec![0;size as usize];
        k::dt_gate_input(i,&mut text).unwrap();
        let path=String::from_utf8(text).unwrap();
        if k::dt_gate_walk(i).unwrap() {
            walk(&root,&root.join(path),&mut files)?;
        } else {
            files.push(path)
        }
    }
    let mut buffer=vec![];
    for id in order(&files) {
        let name=&files[id as usize];
        let result=std::fs::read(root.join(name));
        let bytes=match result {
            Ok(bytes)=>Some(bytes),
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>None,
            Err(e)=>return Err(format!("{name}: {e}")),
        };
        frame(name,bytes.as_deref(),&mut buffer);
    }
    Ok(hash(&buffer))
}

fn check_checksum(path:&Path,bytes:&[u8])->Result<(),String>{
    let checksum=std::fs::read_to_string(path.with_extension("sha256"))
        .map_err(|e|format!("gate digest: {e}; run {REFRESH}"))?;
    if k::dt_gate_checksum(bytes,checksum.as_bytes()).unwrap() {return Ok(())}
    Err(format!("gate expectations digest changed; run {REFRESH}"))
}

fn publish(path:&Path,bytes:&[u8],mode:u32)->Result<(),String>{
    let temp=path.with_extension("json.tmp");
    for completed in 0.. {
        match k::dt_gate_publish(mode,completed).unwrap() {
            0=>return Ok(()),
            1=>std::fs::create_dir_all(path.parent().expect("gate directory")).map_err(|e|e.to_string())?,
            2=>std::fs::write(&temp,bytes).map_err(|e|e.to_string())?,
            3=>std::fs::rename(&temp,path).map_err(|e|e.to_string())?,
            4=>std::fs::write(path.with_extension("sha256"),digest(bytes,true)).map_err(|e|e.to_string())?,
            5=>{
                if !k::dt_gate_same(&read_record(path)?,bytes).unwrap() {
                    return Err(format!("gate record differs from fresh Lean derivation; run {REFRESH}"))
                }
            },
            6=>check_checksum(path,bytes)?,
            _=>unreachable!()
        }
    }
    unreachable!()
}

fn verify_derivation(path:&Path,derived:&[u8])->Result<(),String>{publish(path,derived,1)}
fn write_record(path:&Path,bytes:&[u8])->Result<(),String>{publish(path,bytes,2)}
