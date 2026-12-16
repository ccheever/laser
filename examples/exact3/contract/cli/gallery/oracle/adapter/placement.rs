fn path_ids(a:&Path,b:&Path)->(Vec<u32>,Vec<u32>){
    let prefix=[Part::RootDir,Part::Normal("target".as_ref()),Part::Normal("node_modules".as_ref())];
    let mut text=Vec::new();
    let mut ends=Vec::new();
    for c in prefix.into_iter().chain(a.components()).chain(b.components()) {
        text.extend_from_slice(c.as_os_str().as_encoded_bytes());
        ends.push(text.len().try_into().unwrap());
    }
    let mut ids=vec![0;ends.len()];
    let n=path_keys::cli_path_keys(&text,&ends,&mut ids).unwrap();
    assert!(n>=3);
    let (x,y)=ids[3..].split_at(a.components().count());
    (x.to_vec(),y.to_vec())
}


fn placement_code(root:&Path,canon:&Path,repository:Option<&Path>)->u32{
    let (a,b)=path_ids(root,canon);
    let depth=repository.map_or(u32::MAX,|p|p.components().count().try_into().unwrap());
    let result=place::cli_gallery_scope(&a,&b,depth).unwrap();
    if let Some(trace)=std::env::var_os("CLI_GALLERY_TRACE") {
        use std::io::Write;
        let thread=std::thread::current();
        let caller=if std::env::args_os().nth(1).as_deref()==Some(std::ffi::OsStr::new("gallery")){
            "contract gallery"
        }else{thread.name().unwrap_or("unnamed")};
        let row=format!("{caller}\t{result}\n");
        std::fs::OpenOptions::new().append(true).open(trace).unwrap()
            .write_all(row.as_bytes()).unwrap();
    }
    result
}

fn relative(from:&Path,to:&Path)->String{
    let (a,b)=path_ids(from,to);
    let mut text=Vec::new();
    let mut ends=Vec::new();
    for c in to.components(){
        text.extend_from_slice(c.as_os_str().to_string_lossy().as_bytes());
        ends.push(text.len().try_into().unwrap());
    }
    let mut dst=vec![0;text.len()+ends.len()+3*a.len()];
    let n=place::cli_gallery_relative(&a,&b,&ends,&text,&mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}
