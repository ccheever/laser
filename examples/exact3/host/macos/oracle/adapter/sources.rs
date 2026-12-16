pub(crate) fn sources(app:&Path,names:&[String])->Result<Vec<PathBuf>,String>{
    sources_batched(app,names,u32::MAX as usize,crate::adapter::WINDOW)
}

fn sources_batched(app:&Path,names:&[String],batch:usize,width:usize)->Result<Vec<PathBuf>,String>{
    let mut result=Vec::new();
    let mut remaining=names;
    loop {
        let (part,rest)=remaining.split_at(remaining.len().min(batch));
        result.extend(source_batch(app,part,width)?);
        if rest.is_empty(){return Ok(result)}
        remaining=rest;
    }
}

fn source_batch(app:&Path,names:&[String],width:usize)->Result<Vec<PathBuf>,String>{
    use crate::adapter::{k,render,launch_text};
    let mut result=Vec::new();
    let mut files=Vec::new();
    let mut state=[0;3];
    let mut relative=String::new();
    let mut dir=PathBuf::new();
    let mut entries=None::<fs::ReadDir>;
    let mut entry=None::<fs::DirEntry>;
    let mut failure=String::new();
    let count=names.len() as u32; // bounded by the session batch
    let mut reply=0;
    let mut path=PathBuf::new();
    loop {
        let action=k::mac_launch_session(count,reply,path.as_os_str().as_encoded_bytes(),&mut state).unwrap();
        if action==13 {files.push(std::mem::take(&mut path))}
        path.clear();
        reply=match action {
            1..=4=>{
                if action==1 {
                    let name=&names[state[2] as usize];
                    relative=if name.len()<=width {render(|dst|k::mac_launch_dir(name.as_bytes(),dst))}
                        else {launch_text(name,None,width)};
                    dir=app.to_owned();
                }
                dir.push(relative.split('/').nth(action as usize-1).unwrap());
                if dir.symlink_metadata().is_ok_and(|m|m.is_dir()){1}else{2}
            }
            5=>match fs::read_dir(&dir) {
                Ok(e)=>{entries=Some(e);1}
                Err(e)=>{failure=e.to_string();2}
            },
            6|13=>match entries.as_mut().unwrap().next(){
                None=>3,
                Some(Err(e))=>{failure=e.to_string();2}
                Some(Ok(e))=>{path=e.path();entry=Some(e);1}
            },
            7=>{
                let e=entry.take().unwrap();
                path=e.path();
                if e.file_type().is_ok_and(|k|k.is_file()){1}else{2}
            }
            8=>{
                entry=None;
                entries=None;
                result.extend(crate::adapter::ordered(std::mem::take(&mut files)));
                1
            }
            9..=12=>return Err(if relative.len()<=width {
                render(|dst|k::mac_launch_error(action,relative.as_bytes(),failure.as_bytes(),dst))
            } else {launch_text(&relative,Some((action,&failure)),width)}),
            14=>return Ok(result),
            _=>panic!("invalid launch completion")
        };
    }
}
