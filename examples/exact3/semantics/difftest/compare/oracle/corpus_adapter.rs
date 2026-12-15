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
