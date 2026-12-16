    use crate::fe_packet::FeKeys;
    // Keep each successful parser result in snapshot order. K selects
    // the last occurrence of a file and the first spelling of a token.
    let parsed:Vec<_>=snap.iter().filter_map(|(path,text,_)|
        Some((path.as_str(),exact_forma::parse(text).ok()?))).collect();
    let files=FeKeys::find(parsed.iter().map(|d|d.0),ops.iter().map(|v|v.0.as_str()),true);
    let mut lines=FeKeys::default();
    let mut names=Vec::new();
    let key=|file:u32,token:bool,s:&str| {
        let mut bytes=file.to_le_bytes().to_vec();
        bytes.push(u8::from(token));
        bytes.extend_from_slice(s.as_bytes());
        bytes
    };
    for (i,(_,design)) in parsed.iter().enumerate(){
        let file=u32::try_from(i).unwrap();
        for e in &design.params {
            let name=e.name.value.as_str();
            let id=u32::try_from(names.len()).unwrap();
            names.push(name);
            lines.push(&key(file,false,name),id);
            if let Ok(p)=resolver.resolve(name){lines.push(&key(file,true,&p.token),id)}
        }
    }
    let inserted=lines.len();
    let mut batch=vec![];
    let mut limit=None;
    for (i,(_,op)) in ops.iter().enumerate() {
        let (name,tag)=match op {
            Op::SetParam{name,..}=>(name,0),
            Op::UnsetParam{name,when,..}=>(name,if when.is_empty(){2}else{1}),
            _=>continue,
        };
        // The original checks size before resolving any new spelling.
        // A written, unresolved unset may still repair an invalid line.
        if let Some((id,why))=exact_forma::over_name(name) {
            if tag==0 || !names.iter().any(|s|s.len()==name.len()) {
                limit=Some(json!({"message":format!("{id}: {why}"),"id":id}));
                break
            }
        }
        let found=resolver.resolve(name);
        lines.push(&key(files[i],false,name),0);
        lines.push(&key(files[i],true,found.as_ref().map_or("",|p|p.token.as_str())),0);
        batch.push((i,name,tag,found));
    }
    let ids=lines.resolve(inserted,false,false);
    let libraries=FeKeys::find(app.library.iter().filter(|v|v.2.library).map(|v|v.0.as_str()),
        batch.iter().map(|v|v.3.as_ref().map_or("",|p|p.identity.as_str())),false);
    let (mut bytes,mut rows,mut positions)=(Vec::new(),Vec::<u32>::new(),Vec::new());
    // Apply the successfully resolved prefix even when a later name fails.
    let resolution=(||->Result<(),Value>{
        for (j,(i,name,tag,found)) in batch.into_iter().enumerate() {
            let file=&ops[i].0;
            let at=inserted+2*j;
            if tag!=0 && ids[at]!=u32::MAX && found.is_err(){continue}
            if let Some((id,why))=exact_forma::over_name(name){
                return Err(json!({"message":format!("{id}: {why}"),"id":id}));
            }
            let p=found.map_err(|e|{
                let message=exact_forma::bounded_words(format!("{}: {}",e.id,e.message));
                json!({"message":message,"id":e.id})
            })?;
            let line=names.get(ids[at+1] as usize).copied();
            let library=libraries[j]!=u32::MAX;
            for text in [file.as_str(),&p.token,name,line.unwrap_or(""),&p.full]{
                rows.extend([u32::try_from(bytes.len()).unwrap(),text.len().try_into().unwrap()]);
                bytes.extend(text.bytes());
            }
            rows.extend([u32::from(line.is_some()),u32::from(library),tag]);
            positions.push(i);
        }
        if let Some(e)=limit{return Err(e)}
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
