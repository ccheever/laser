    let dir=std::env::temp_dir().join(format!("contract-forma-{}",std::process::id()));
    let mut state=[0,0,svgs.len().try_into().unwrap(),0];
    let mut error=None;
    let mut bytes=Vec::new();
    let mut session=contract::CompileSession::new();
    let mut result=None;
    let packages=svgs.iter().map(|r|u8::from(r.2.is_some())).collect::<Vec<_>>();
    loop {
        let code=crate::fs_ffi::cli_forma_admission_with_overlay(&mut state,app.is_some(),
            app.as_ref().is_some_and(|r|!r.1.as_os_str().is_empty()),&packages,u32::from(error.is_some())).unwrap();
        let row=state[1] as usize;
        if code==12 {
            let _=std::fs::remove_dir_all(&dir);
            continue;
        }
        error=match code {
            1=>std::fs::remove_dir_all(&dir).err(),
            2=>std::fs::create_dir_all(&dir).err(),
            3=>std::fs::write(dir.join("app.forma"),src).err(),
            4=>std::fs::write(dir.join("app.contract"),"component App\n  view\n    column\n").err(),
            5=>match contract_lower::icons::read_confined(&svgs[row].0,svgs[row].2.as_ref().unwrap()) {
                Ok(b)=>{bytes=b;None},Err(_)=>Some(std::io::ErrorKind::NotFound.into())
            },
            6=>if svgs[row].0.is_file(){None}else{Some(std::io::ErrorKind::NotFound.into())},
            7=>match std::fs::read(&svgs[row].0){Ok(b)=>{bytes=b;None},Err(e)=>Some(e)},
            8=>dir.join("assets").join(svgs[row].1).parent().and_then(|p|std::fs::create_dir_all(p).err()),
            9=>std::fs::write(dir.join("assets").join(svgs[row].1),&bytes).err(),
            10=>{session.set_design_overlay(Some((app.as_ref().unwrap().1.clone(),src.into())));None},
            11=>{
                result=Some(match &app {
                    Some((path,_))=>session.compile_path_all(path,false),
                    None=>contract::compile_path_all(&dir.join("app.contract"),false),
                });
                None
            }
            13=>break,
            14=>return Err(format!("{}: {}",dir.display(),error.unwrap())),
            _=>panic!("invalid admission completion"),
        }
    }
    let result=result.unwrap();
    if app.is_some() {
        return Ok(match result {
            Ok(_)=>Vec::new(),
            Err(all)=>all.into_iter().map(|e|(e.file.map(PathBuf::from),e.span.line,e.span.col,e.id,e.message)).collect(),
        });
    }
