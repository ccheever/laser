// Frame slots hold OS handles. The next operation and active depth come
// from K. Subdirectory completion drops the corresponding ReadDir.
fn walk(src:&Path,dst:Option<&Path>)->Result<u64,(std::io::Error,String)>{
    let mut frames=Vec::<(PathBuf,PathBuf,Option<fs::ReadDir>)>::new();
    let mut from=src.to_owned();
    let mut to=dst.unwrap_or_else(||Path::new("")).to_owned();
    let mut entry=None::<fs::DirEntry>;
    let mut state=[0u64;3];
    let mut reply=0;
    let mut size=0;
    let mut failure=None;
    loop {
        let op=crate::adapter::k::mac_tree(dst.is_some(),reply,size,&mut state).unwrap();
        let level=state[1] as usize;
        if op==10{return Ok(state[2])}
        if op==11{return Err(failure.take().unwrap())}
        let mut context=String::new();
        let result=(||->std::io::Result<u32>{
            match op{
                1=>return Ok(if from.is_dir(){1}else{2}),
                2=>{
                    context=format!("create {}: ",to.display());
                    fs::create_dir_all(&to)?;
                }
                3=>{
                    context=format!("read {}: ",from.display());
                    let dir=fs::read_dir(&from)?;
                    frames.push((std::mem::take(&mut from),std::mem::take(&mut to),Some(dir)));
                }
                4=>{
                    let frame=&mut frames[level];
                    entry=frame.2.as_mut().unwrap().next().transpose()?;
                    return Ok(if entry.is_some(){1}else{2})
                }
                5=>{
                    let e=entry.take().unwrap();
                    from=e.path();
                    to=frames[level].1.join(e.file_name());
                    let directory=if dst.is_some(){from.is_dir()}else{
                        let meta=e.metadata()?;
                        size=meta.len();
                        meta.is_dir()
                    };
                    return Ok(if directory{1}else{2})
                }
                6=>return Ok(if to.exists(){1}else{2}),
                7=>fs::remove_file(&to)?,
                8=>{
                    context=format!("copy {} -> {}: ",from.display(),to.display());
                    fs::copy(&from,&to)?;
                }
                9=>frames.truncate(level),
                _=>panic!("invalid directory request")
            }
            Ok(1)
        })();
        reply=match result{
            Ok(code)=>code,
            Err(e)=>{failure=Some((e,context));3}
        };
    }
}
pub(super) fn directory_bytes(path:&Path)->std::io::Result<u64>{
    walk(path,None).map_err(|(e,_)|e)
}
pub(super) fn copy_dir_recursive(src:&Path,dst:&Path)->Result<(),String>{
    walk(src,Some(dst)).map(|_|()).map_err(|(e,context)|format!("{context}{e}"))
}
