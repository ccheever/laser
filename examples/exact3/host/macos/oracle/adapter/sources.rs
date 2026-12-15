pub(crate) fn sources(app: &Path, names: &[String]) -> Result<Vec<PathBuf>, String> {
    use crate::adapter::{k,render};
    let mut result=Vec::<PathBuf>::new();
    for name in names {
        let relative=render(|dst|k::mac_launch_dir(name.as_bytes(),dst));
        let start=result.len();
        let mut components=relative.split('/');
        let mut dir=app.to_owned();
        let mut entries=None::<fs::ReadDir>;
        let mut entry=None::<fs::DirEntry>;
        let mut state=[0u32;2];
        let mut action=k::mac_launch_step(0,&[],&mut state).unwrap();
        let mut failure=None;
        loop {
            let mut path=PathBuf::new();
            let reply=match action {
                1..=4=>{
                    dir.push(components.next().unwrap());
                    if dir.symlink_metadata().is_ok_and(|m|m.is_dir()){1}else{2}
                }
                5=>match fs::read_dir(&dir) {
                    Ok(e)=>{entries=Some(e);1}
                    Err(e)=>{failure=Some(e);2}
                },
                6=>match entries.as_mut().unwrap().next(){
                    None=>3,
                    Some(Err(e))=>{failure=Some(e);2}
                    Some(Ok(e))=>{path=e.path();entry=Some(e);1}
                },
                7=>{
                    let e=entry.take().unwrap();
                    path=e.path();
                    if e.file_type().is_ok_and(|k|k.is_file()){1}else{2}
                }
                8=>break,
                9=>return Err(format!("launch requires an app directory at {relative} with Swift sources")),
                10=>return Err(format!("launch requires regular Swift files with UTF-8 paths in {relative}")),
                11=>return Err(format!("launch requires Swift sources in {relative}/*.swift")),
                12=>return Err(format!("read {relative}: {}",failure.unwrap())),
                _=>panic!("invalid launch completion")
            };
            let raw=path.as_os_str().as_encoded_bytes();
            let old=action;
            action=k::mac_launch_step(reply,raw,&mut state).unwrap();
            if old==7 && action==6 {
                let mut previous=Vec::new();
                for p in &result[start..] {
                    let bytes=p.as_os_str().as_encoded_bytes();
                    previous.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
                    previous.extend(bytes);
                }
                let index=k::mac_launch_insert(&previous,raw).unwrap();
                result.insert(start+index as usize,path);
            }
        }
    }
    Ok(result)
}
