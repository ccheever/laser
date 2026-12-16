pub fn why_path_json(path:&Path, query:&str, stdin_src:Option<&str>) -> serde_json::Value {
    let mut state=[0;4];
    let mut op=cli_k::cli_why_step(0,stdin_src.is_some(),0,&mut state).unwrap();
    let mut src=stdin_src.unwrap_or_default().to_owned();
    let mut root=std::path::PathBuf::new();
    let mut canonical=std::path::PathBuf::new();
    let mut cx=crate::cx::CompileCx::empty();
    let mut held=[0;5];
    let mut sources=None;
    let mut file=None;
    let mut matches=Vec::new();
    let mut errors=Vec::new();
    let error=|e:&CompileError|serde_json::from_str(&e.to_json())
        .unwrap_or_else(|_|serde_json::json!({"message":e.to_string()}));
    loop {
        let mut flag=false;
        let mut count=0;
        match op {
            1=>match std::fs::read_to_string(path) {
                Ok(s)=>src=s,
                Err(e)=>{
                    flag=true;
                    errors.push(serde_json::Value::String(format!("{}: {e}",path.display())));
                }
            },
            2=>match crate::app_root(path) {
                Ok(p)=>root=p,
                Err(es)=>{
                    flag=true;
                    errors.extend(es.iter().map(|e|serde_json::Value::String(e.to_string())));
                }
            },
            3=>{
                canonical=path.canonicalize().unwrap_or_else(|_|path.to_path_buf());
                flag=canonical==path;
            }
            4|5=>{
                let paths=[path,canonical.as_path()];
                let key=u32::from(canonical!=path);
                assert!(cli_k::cli_query_overlay(op,key,0,0,&mut held).unwrap());
                if op==5 {
                    let text=std::sync::Arc::<str>::from([src.as_str()][held[3] as usize]);
                    for &id in &held[..held[4] as usize] {
                        cx.contract_overlays.insert(paths[id as usize].to_owned(),text.clone());
                    }
                }
            }
            6=>{
                let mut refused=crate::sources::Refused::default();
                match crate::sources::load_partial_in(&mut cx,path,&src,&root,&mut refused) {
                    Ok((f,units))=>{
                        sources=Some(units);
                        file=Some(f);
                        errors.extend(refused.errors.iter().map(error));
                    }
                    Err(es)=>{flag=true;errors.extend(es.iter().map(error));}
                }
            }
            7|11=>{let _=contract_syntax::normalize_merged(file.as_mut().unwrap());}
            8=>{
                let f=file.as_ref().unwrap();
                let srcs=sources.as_ref().unwrap();
                let prov=ProvenanceCtx{sources:srcs,app_root:&root};
                let checked=match contract_types::check_all(f,false,contract_lower::tags::style,None) {
                    Ok(c)=>Some(c),
                    Err(es)=>{
                        errors.extend(es.into_iter().map(|e|error(&resolved(srcs,CompileError::from(e)))));
                        None
                    }
                };
                matches=collect_why_matches(f,checked.as_ref().map(|c|&c.types),Some(&prov),query);
                flag=!errors.is_empty();
            }
            9=>{
                assert!(cli_k::cli_query_overlay(9,u32::from(canonical!=path),0,0,&mut held).unwrap());
                let text=[src.as_str()][held[3] as usize];
                let units=crate::sources::read_all_in(&mut cx,path,text,&root);
                count=units.texts.len().try_into().unwrap();
                sources=Some(units);
            }
            10=>{
                let i=state[3];
                let units=sources.as_ref().unwrap();
                let text=&units.texts[source_id(units,0,i).unwrap()];
                file=match contract_syntax::parse_source_partial(text,i) {
                    Ok(f)=>Some(f),Err(p)=>p.file.map(|b|*b)
                };
                flag=file.is_none();
            }
            12=>{
                let prov=ProvenanceCtx{sources:sources.as_ref().unwrap(),app_root:&root};
                matches.extend(collect_why_matches(file.as_ref().unwrap(),None,Some(&prov),query));
            }
            100=>return serde_json::json!({"query":query,"matches":matches}),
            101=>return serde_json::json!({"query":query,"partial":true,"matches":matches,"errors":errors}),
            _=>panic!("why request {op}")
        }
        op=cli_k::cli_why_step(op,flag,count,&mut state).unwrap();
    }
}

fn source_id(units:&crate::sources::Sources,op:u32,id:u32)->Option<usize> {
    let paths:Vec<_>=(0..units.paths().len() as u32).collect();
    let mut dst=[0];
    cli_k::cli_query_sources(op,id,&paths,&[],&mut dst).unwrap().then_some(dst[0] as usize)
}

fn resolved(units:&crate::sources::Sources,mut err:CompileError)->CompileError {
    let n=units.paths().len() as u32;
    let paths:Vec<_>=(0..n).collect();
    let mut spans=vec![err.span.source_id,err.file.as_ref().map_or(u32::MAX,|_|n)];
    for (i,r) in err.related.iter().enumerate() {
        spans.extend([r.span.source_id,r.file.as_ref().map_or(u32::MAX,|_|n+1+i as u32)]);
    }
    let mut files=vec![0;1+err.related.len()];
    assert!(cli_k::cli_query_sources(1,0,&paths,&spans,&mut files).unwrap());
    err.file=Some(units.paths()[files[0] as usize].clone().into());
    for (r,id) in err.related.iter_mut().zip(&files[1..]) {
        if let Some(path)=units.paths().get(*id as usize) {r.file=Some(path.clone());}
    }
    err
}
