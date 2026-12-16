    fn inspect_compile(app:&Path, session:Option<&mut contract::CompileSession>, verification:bool,
                       refuse:impl FnOnce(contract::CompileError)->String)->Result<Self,String>{
        use std::os::unix::ffi::OsStrExt;
        let explicit=session.is_some();
        let advance=|stage,ok| k::ce_compiled_new(stage,explicit,verification,ok).unwrap();
        let mode=advance(0,true);
        let result=match mode{
            1=>contract::compile_path_mapped(app),
            2=>session.unwrap().compile_path_mapped(app),
            3=>contract::compile_path_for_verification(app),
            _=>unreachable!(),
        };
        let (plan,map)=match advance(mode,result.is_ok()){
            4=>result.ok().unwrap(),
            5=>return Err(refuse(result.err().unwrap())),
            _=>unreachable!(),
        };
        let bytes=app.as_os_str().as_bytes();
        let end=k::ce_inspect_directory(bytes).unwrap() as usize;
        let parent=if end==0{Path::new(".")}else{Path::new(std::ffi::OsStr::from_bytes(&bytes[..end]))};
        let directory=parent.canonicalize();
        match advance(4,directory.is_ok()){
            0=>Err(directory.unwrap_err().to_string()),
            6=>Self::mapped(plan,&map,directory.unwrap()),
            _=>unreachable!()
        }
    }

