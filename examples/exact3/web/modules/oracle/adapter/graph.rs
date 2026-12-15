    let raw=fs::read(meta).map_err(|e|e.to_string())?;
    let mut normalized=vec![0;raw.len()+64];
    let mut tape=vec![0;raw.len()];
    let mut names=vec![0;raw.len()];
    let mut ends=vec![0;raw.len()];
    let mut meta=[0;3];
    let count=loop {
        match crate::kw::k::web_modules_graph(&raw,&mut tape,&mut normalized,&mut names,&mut ends,&mut meta).unwrap(){
            -1=>normalized.resize(normalized.len().checked_mul(2).unwrap(),0),
            -5=>return Err("missing provider inputs".into()),
            n if n<0=>return Err("invalid provider metadata".into()),
            n=>break n as usize
        }
    };
    let mut start=0;
    for &end in &ends[..meta[0] as usize] {
        let name=std::str::from_utf8(&names[start..end as usize]).unwrap();
        let path=app.join(name).canonicalize().map_err(|e|e.to_string())?;
        if crate::kw::k::web_modules_asset(app.to_string_lossy().as_bytes(),path.to_string_lossy().as_bytes(),0,0,&mut []).unwrap()!=0{
            return Err(format!("{file}: dependency {name} is outside the app"))
        }
        start=end as usize;
    }
    match meta[2] {
        1=>return Err("missing provider output".into()),
        2=>return Err(format!("{file}: package styles and assets separately")),
        3=>return Err("missing provider exports".into()),
        _=>()
    }
    let names=&names[start..meta[1] as usize];
    let ends=&mut ends[meta[0] as usize..count];
    for end in ends.iter_mut(){*end-=start as u32;}
