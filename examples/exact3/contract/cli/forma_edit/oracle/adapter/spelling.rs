    let (mut bytes,mut rows,mut positions)=(Vec::new(),Vec::<u32>::new(),Vec::new());
    // Apply the successfully resolved prefix even when a later name fails.
    let resolution=(||->Result<(),Value>{
        for (i,(file,op)) in ops.iter().enumerate() {
            let (name,tag)=match op {
                Op::SetParam{name,..}=>(name,0),
                Op::UnsetParam{name,when,..}=>(name,if when.is_empty(){2}else{1}),
                _=>continue,
            };
            if tag!=0 && parsed.get(file.as_str()).is_some_and(|d|d.params.iter().any(|e|e.name.value==*name)) && resolver.resolve(name).is_err(){continue}
            if let Some((id,why))=exact_forma::over_name(name){
                return Err(json!({"message":format!("{id}: {why}"),"id":id}));
            }
            let p=resolver.resolve(name).map_err(|e|{
                let message=exact_forma::bounded_words(format!("{}: {}",e.id,e.message));
                json!({"message":message,"id":e.id})
            })?;
            let line=lines.get(file.as_str()).and_then(|map|map.get(p.token.as_str()));
            let library=app.library.iter().any(|(id,_,d)|*id==p.identity && d.library);
            for text in [file.as_str(),&p.token,name,line.map_or("",String::as_str),&p.full]{
                rows.extend([u32::try_from(bytes.len()).unwrap(),text.len().try_into().unwrap()]);
                bytes.extend(text.bytes());
            }
            rows.extend([u32::from(line.is_some()),u32::from(library),tag]);
            positions.push(i);
        }
        Ok(())
    })();
    if !positions.is_empty(){
        let mut chosen=vec![0;2*positions.len()];
        assert_eq!(crate::fe::cli_param_names(&bytes,&rows,&mut chosen),Ok(chosen.len() as i64));
        let string=|pos:u32|{
            let i=pos as usize;
            let start=rows[i] as usize;
            std::str::from_utf8(&bytes[start..start+rows[i+1] as usize]).unwrap().to_owned()
        };
        for (pos,pair) in positions.into_iter().zip(chosen.chunks_exact(2)){
            let (name,respell)=match &mut ops[pos].1 {
                Op::SetParam{name,respell,..}|Op::UnsetParam{name,respell,..}=>(name,respell),
                _=>unreachable!(),
            };
            *name=string(pair[0]);
            if pair[1]!=u32::MAX{*respell=Some(string(pair[1]))}
        }
    }
    resolution
