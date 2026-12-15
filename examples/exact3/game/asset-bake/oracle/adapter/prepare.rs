    let report=directory(assets,out,declared,named,hz,seeds,false)?;
    Ok(Prepared{baked:report.baked,seeds})
}

fn issue(path:&Path,why:&str,code:u32)->String{
    let at=path.display().to_string();
    let write=|dst:&mut[u8]|ab_bridge::ab_disk_issue(at.as_bytes(),why.as_bytes(),code,dst).unwrap()as usize;
    let mut dst=vec![0;write(&mut [])];
    assert_eq!(write(&mut dst),dst.len());
    String::from_utf8(dst).unwrap()
}

fn directory(assets:&Path,out:&Path,declared:Vec<Asset>,named:Vec<Named>,hz:u32,seeds:Seeds,publish:bool)->Result<Report,Vec<String>>{
    let mut state=[0;2];
    let mut inputs=Inputs{root:assets.display().to_string(),files:vec![],declared,named,hz};
    let (mut memo,mut report,mut faults)=(None,None,None);
    loop{
        match ab_bridge::ab_directory(&mut state,publish,faults.is_some()).unwrap(){
            1=>if let Err(e)=walk(assets,"",&mut inputs.files,seeds){faults=Some(vec![e]);},
            2=>memo=Some(read_memo(out)),
            3=>match bake(&inputs,memo.as_ref().unwrap(),seeds){
                Ok(baked)=>report=Some(Report{baked,written:0}),
                Err(e)=>faults=Some(e.iter().map(ToString::to_string).collect()),
            },
            4=>match write_dir(out,Prepared{baked:report.take().unwrap().baked,seeds}){
                Ok(done)=>report=Some(done),
                Err(e)=>faults=Some(e),
            },
            5=>return Ok(report.unwrap()),
            6=>return Err(faults.unwrap()),
            _=>unreachable!(),
        }
    }
}

