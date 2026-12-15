    let mut paths=Vec::<(PathBuf,PathBuf)>::new();
    let mut swapped=vec![0;artifacts.len()];
    let mut cursor=[0;2];
    let mut reply=0;
    let mut to=PathBuf::new();
    let mut name=std::ffi::OsString::new();
    let mut kind=None::<fs::FileType>;
    let mut same=false;
    let mut link=false;
    let mut directory=None::<fs::ReadDir>;
    let mut member=None::<fs::DirEntry>;
    let mut failure=String::new();
    loop{
        let op=crate::adapter::k::mac_preflight(reply,same,link,name.as_encoded_bytes(),&mut swapped,&mut cursor).unwrap();
        if op==9{break}
        let from=artifacts[cursor[1] as usize];
        reply=match op{
            1=>if from.parent()==Some(stage.path()){1}else{2},
            2=>match from.file_name(){
                Some(n)=>{name=n.to_owned();to=dest.join(n);1},
                None=>2
            },
            3=>match from.symlink_metadata(){
                Ok(meta)=>{kind=Some(meta.file_type());link=meta.file_type().is_symlink();1},
                Err(e)=>{failure=e.to_string();3}
            },
            4=>match to.symlink_metadata(){
                Ok(meta)=>{same=Some(meta.file_type())==kind;1},
                Err(e) if e.kind()==std::io::ErrorKind::NotFound=>2,
                Err(_)=>3
            },
            5=>match fs::read_dir(&to){
                Ok(d)=>{directory=Some(d);1},
                Err(e)=>{failure=e.to_string();3}
            },
            6=>match directory.as_mut().unwrap().next(){
                Some(Ok(e))=>{member=Some(e);1},
                None=>2,
                Some(Err(e))=>{failure=e.to_string();3}
            },
            7=>{
                let e=member.take().unwrap();
                name=e.file_name();
                match e.file_type(){
                    Ok(t)=>if t.is_file(){1}else{2},
                    Err(e)=>{failure=e.to_string();3}
                }
            }
            8=>{directory=None;paths.push((from.to_owned(),std::mem::take(&mut to)));1},
            10=>return Err("release artifact is outside its staging directory".into()),
            11=>return Err("missing artifact name".into()),
            12=>return Err(failure),
            13=>return Err(format!("cannot replace {} with this artifact",to.display())),
            14=>return Err(format!("preserving unrelated files in {}",to.display())),
            _=>panic!("invalid preflight request")
        }
    }
