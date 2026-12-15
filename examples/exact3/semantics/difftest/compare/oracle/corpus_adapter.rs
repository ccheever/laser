pub fn expectations_on(s:&Scripted,plan:&exact_plan::Plan,rust:&[String])->Result<(),String>{
    let steps=chunks(rust);
    let tags=s.items.iter().map(|item|match item {
        Item::Event(_)=>0,Item::Expect(..)=>1,Item::Observe(_)=>2,Item::Settle{..}=>3,Item::Until{..}=>4,
    }).collect::<Vec<_>>();
    let mut job=[0;3];
    let mut passed=true;
    loop {
        let op=dt_ffi::dt_expectations_on(&tags,passed,&mut job).unwrap();
        match op {
            0=>return Ok(()),
            2=>return Err("clock step was not expanded".into()),
            _=>{}
        }
        let Item::Expect(e,_)=&s.items[job[0] as usize] else {unreachable!()};
        let k=job[1] as usize;
        let step=steps.get(k).copied().unwrap_or(&[]);
        if op==3 {return Err(format!("after step {k}: {e:?} does not hold; the runner shows:\n  {}",step.join("\n  ")))}
        passed=match e {
            Expect::State(name,comparison,values)=>script::state_holds(crate::state_path::value(plan,step,name),*comparison,values),
            Expect::Text(id,v)=>{
                let (data,ends)=dt_pack(step);
                dt_ffi::dt_expect_view(data.as_bytes(),&ends,observe::quote(id).as_bytes(),observe::quote(v).as_bytes(),false,false).unwrap()
            }
            Expect::Tree(id,present)=>{
                let (data,ends)=dt_pack(step);
                dt_ffi::dt_expect_view(data.as_bytes(),&ends,observe::quote(id).as_bytes(),&[],true,*present).unwrap()
            }
        };
    }
}

fn dt_name(name:&str,kind:u32)->String{
    let n=dt_ffi::dt_corpus_name(name.as_bytes(),kind,&mut []).unwrap();
    let mut dst=vec![0;n as usize];
    dt_ffi::dt_corpus_name(name.as_bytes(),kind,&mut dst).unwrap();
    String::from_utf8(dst).unwrap()
}

pub(crate) fn stored_variant(s:&Scripted)->Scripted{
    Scripted{
        case:Case{name:dt_name(&s.case.name,1),stored:true,
            seed:Some(s.case.seed.unwrap_or_else(||seed_of(&s.case.name))),..s.case.clone()},
        items:s.case.events.iter().cloned().map(Item::Event).collect(),
        delivery:s.delivery.clone(),
    }
}

pub fn stored_variants(cases:Vec<Scripted>)->Vec<Scripted>{
    let mut out=vec![];
    for s in cases {
        let flags=compile(&s.case).map(|p|p.slots.iter().map(|r|u8::from(r.persist)).collect::<Vec<_>>()).unwrap_or_default();
        let variant=dt_ffi::dt_corpus_variant(&flags,&[],false,false).unwrap().then(||stored_variant(&s));
        out.push(s);
        out.extend(variant);
    }
    out
}

pub fn prerendered_variants(cases:Vec<Scripted>)->Vec<Scripted>{
    let mut out=vec![];
    for s in cases {
        let variant=dt_ffi::dt_corpus_variant(&[],s.case.source.as_bytes(),true,s.case.prerendered).unwrap().then(||Scripted{
            case:Case{name:dt_name(&s.case.name,2),prerendered:true,..s.case.clone()},
            items:s.case.events.iter().cloned().map(Item::Event).collect(),
            delivery:s.delivery.clone(),
        });
        out.push(s);
        out.extend(variant);
    }
    out
}

pub fn explore(name:&str,source:&str,path:Option<&Path>)->Scripted{
    let probe=Case{seed:None,name:name.into(),source:source.into(),events:vec![],path:path.map(Path::to_path_buf),
                   stored:false,prerendered:false,launch:Default::default()};
    let plan=compile(&probe);
    let compiled=plan.is_ok();
    let lines=plan.map(|p|{
        let oracle=oracle::Oracle::new(&p,seed_of(name));
        observe::run(p,oracle,&[]).0
    }).unwrap_or_default();
    let (text,ends)=dt_pack(&lines);
    let mut job=[0;5];
    let mut events=vec![];
    loop {
        let op=dt_ffi::dt_explore(compiled,text.as_bytes(),&ends,&mut job).unwrap();
        events.push(match op {
            0=>break,
            1=>script::Event::Tap(text[job[3] as usize..job[4] as usize].into()),
            2=>script::Event::InputLand,
            3=>script::Event::Clock(f64::from(job[3])),
            _=>unreachable!(),
        });
    }
    let case=Case{name:dt_name(name,3),events:events.clone(),..probe};
    let mut script=Scripted{case,items:events.into_iter().map(Item::Event).collect(),delivery:Default::default()};
    if let Err(error)=crate::settle::expand(&mut script,None){eprintln!("explore delivery: {error}");}
    script
}

fn dt_collect_path(path:&Path,explicit:bool,out:&mut Vec<PathBuf>)->Result<(),String>{
    use std::os::unix::ffi::OsStrExt;
    match dt_ffi::dt_collect(path.as_os_str().as_bytes(),explicit,path.is_file(),path.is_dir()).unwrap() {
        0=>{},
        1=>out.push(path.to_path_buf()),
        2=>{
            let entries=std::fs::read_dir(path).map_err(|e|format!("{}: {e}",path.display()))?;
            for entry in entries {
                let p=entry.map_err(|e|e.to_string())?.path();
                dt_collect_path(&p,false,out)?;
            }
        }
        _=>unreachable!()
    }
    Ok(())
}

pub fn collect(path:&Path,out:&mut Vec<PathBuf>)->Result<(),String>{
    dt_collect_path(path,true,out)
}

fn dt_sorted_files(files:&[PathBuf])->Vec<u32>{
    use std::os::unix::ffi::OsStrExt;
    let mut keys=vec![];
    let mut ends=vec![];
    for file in files {
        let start=keys.len();
        let path=file.as_os_str().as_bytes();
        keys.resize(start+2*path.len()+1,0);
        let n=dt_ffi::dt_corpus_key(path,&mut keys[start..]).unwrap();
        keys.truncate(start+n as usize);
        ends.push(u32::try_from(keys.len()).unwrap());
    }
    let mut order=vec![0;files.len()];
    dt_ffi::dt_gate_order(&keys,&ends,&mut order).unwrap();
    order
}

pub fn corpus(dirs:&[PathBuf])->Result<(Vec<Scripted>,Vec<String>),String>{
    let mut files=vec![];
    for path in dirs {collect(path,&mut files)?;}
    let mut out=vec![];
    let mut errors=vec![];
    for index in dt_sorted_files(&files) {
        let mut path=files[index as usize].clone();
        let mut source=String::new();
        let mut name=String::new();
        let mut error=String::new();
        let mut cases=vec![];
        let (mut action,mut reply)=(0,0);
        loop {
            action=dt_ffi::dt_corpus(action,reply).unwrap();
            reply=0;
            match action {
                1=>path=path.canonicalize().unwrap_or(path),
                2=>match std::fs::read_to_string(&path) {
                    Err(e)=>{error=format!("{}: {e}",path.display());reply=2;}
                    Ok(s)=>source=s,
                },
                3=>{
                    let project=leanrun::project().canonicalize().unwrap_or_else(|_|leanrun::project());
                    name=path.strip_prefix(project).unwrap_or(&path).display().to_string();
                }
                4=>match property_corpus::cases(&path,&name,&source) {
                    Err(e)=>{error=e; reply=2;}
                    Ok(None)=>reply=1,
                    Ok(Some(value))=>cases=value,
                },
                5=>match script::scripted(&name,&source,Some(&path)) {
                    Err(e)=>{error=e; reply=2;}
                    Ok(value)=>{reply=u32::from(value.is_empty());cases=value;}
                },
                6|11=>errors.push(std::mem::take(&mut error)),
                7=>cases.push(explore(&name,&source,Some(&path))),
                8=>cases=stored_variants(cases),
                9=>cases=prerendered_variants(cases),
                10=>out.append(&mut cases),
                12=>return Err(error),
                0=>break,
                _=>unreachable!(),
            }
        }
    }
    Ok((out,errors))
}
