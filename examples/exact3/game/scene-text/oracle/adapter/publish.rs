    let has_bundle=bundle.is_some();
    let assets_published=prepared.is_some();
    let mut locked=None;
    let mut staged=None;
    let mut last=0;
    loop {
        last=st_k::st_publish(last,false,has_bundle,assets_published,rust.is_some(),
            looks.is_some(),seeds.has(Seed::AssetsBeforeSceneStage)).unwrap();
        match last {
            0=>break,
            1=>locked=match lock_bundle(&bundle.as_ref().unwrap().out,seeds){
                Ok(value)=>Some(value),
                Err(e)=>{eprintln!("{e}");return 2}
            },
            2=>staged=match stage_bundle(bundle.take().unwrap(),seeds,
                locked.as_ref().unwrap().1.as_deref(),between){
                Ok(value)=>Some(value),
                Err(())=>return 2,
            },
            3=>{
                let (to,p)=prepared.take().unwrap();
                if let Some(code)=write_assets(to,p){return code}
            },
            4=>{
                if let Some(code)=publish_bundle(staged.take().unwrap(),assets_published,between){return code}
            },
            5=>{
                let path=rust.unwrap();
                if let Err(error)=crate::look_rust(&desc,&verdict,package.unwrap())
                    .and_then(|text|std::fs::write(path,text).map_err(|e|e.to_string())){
                    eprintln!("{path}: {error}");
                    return 2;
                }
            },
            6=>{
                let path=looks.unwrap();
                let part=match crate::look_part(&desc,&verdict){
                    Ok(part)=>part,
                    Err(why)=>{eprintln!("{path}: {why}");return 2}
                };
                if let Err(error)=std::fs::write(path,encode(&part)){
                    eprintln!("{path}: {error}");
                    return 2;
                }
            },
            _=>unreachable!(),
        }
    }
