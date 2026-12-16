    let mut prelude=Vec::new();
    let mut names=Vec::new();
    let mut ends=Vec::new();
    let async_run=meta.flag("async");
    loop {
        let action=crate::ffi::t262_harness(names.len() as u32,meta.includes.len() as u32,raw,async_run).unwrap();
        let name=match action {
            0=>break,
            1=>"assert.js",
            2=>"sta.js",
            3=>"doneprintHandle.js",
            i=>meta.includes[(i-4) as usize].as_str(),
        };
        match files.harness(name) {
            Ok(text)=>{
                let index=names.len() as u32;
                ends.push(0);
                let mut stage=|bytes:&mut [u8]|crate::ffi::t262_stage(index,text.as_bytes(),&mut ends,bytes).unwrap();
                let size=stage(&mut prelude);
                if size>prelude.len() as u64 {
                    prelude.resize(u32::try_from(size).unwrap() as usize,0);
                    assert_eq!(stage(&mut prelude),size);
                }
                names.push(name);
            }
            Err(e)=>return Err(State::Failed(context(1,name,&e))),
        }
    }
    let mut runs=Vec::new();
    for kind in kinds {
        let tag=crate::ffi::t262_kind(kind==Kind::Module,kind==Kind::Script{strict:true}).unwrap();
        let mut text=vec![0;(source.len()+prelude.len()+128).min(u32::MAX as usize)];
        let status=crate::ffi::t262_program(tag,raw,async_run,&prelude,source.as_bytes(),&mut text).unwrap();
        let test_start=(status>>32) as usize;
        assert_ne!(status as u32,u32::MAX);
        text.truncate(status as u32 as usize);
        let text=String::from_utf8(text).unwrap();
        let mut run=run_program_with_prelude(engine,files,path,&text,kind,test_start);
        if let End::Refused(Refused::Unsupported{detail,at:Some(at),..})=&mut run.end{
            let owner=crate::ffi::t262_attribution(tag,raw,*at as u64,&ends).unwrap();
            if let Some(name)=names.get(owner as usize){
                *detail=context(2,name,detail);
            }
        }
        runs.push(run);
    }
