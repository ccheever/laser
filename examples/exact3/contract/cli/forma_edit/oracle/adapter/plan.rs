    let (mut paths,mut rows)=(Vec::new(),Vec::new());
    let mut add=|path:&str,tag:u32|->Result<(),Value>{
        let word=|n:usize|u32::try_from(n).map_err(|_|json!({"message":"path table exceeds the K byte range"}));
        rows.extend([tag,word(paths.len())?,word(path.len())?]);
        paths.extend(path.bytes());
        Ok(())
    };
    for (path,..) in snap { add(path,0)?; }
    for (path,op) in ops { add(path,if matches!(op,ContractOp::SetRowAt(_)){1}else{2})?; }
    for (path,_) in restores { add(path,3)?; }
    let bytes=crate::fe_packet::try_write(rows.len(),|dst|crate::fe::cli_edit_plan(
        &paths,&rows,snap.len() as u32,ops.len() as u32,dst)).map_err(|message|json!({"message":message}))?;
    let mut steps=crate::fe_packet::Reader(&bytes);
    while !steps.0.is_empty() {
        let tag=steps.byte();
        let index=steps.word() as usize;
        if tag==4 {
            let path=&ops[index].0;
            return Err(refuse(path,format!("`{path}` is no file of the app").into()));
        }
        assert_eq!(tag,0);
        let (path,before,_)=&snap[index];
        let mut after=before.clone();
        let mut placed=Vec::new();
        while steps.0.first()==Some(&1) {
            steps.byte();
            let ContractOp::SetRowAt(r)=&ops[steps.word() as usize].1 else{unreachable!()};
            placed.push(r);
        }
        if !placed.is_empty(){
            after=crate::forma_rows::splice(&after,&placed)
                .and_then(|t|contract_syntax::fmt::format(&t).map_err(|e|e.message.into()))
                .map_err(|r|refuse(path,r))?;
        }
        while let Some(&kind @ (2|3))=steps.0.first(){
            steps.byte();
            let i=steps.word() as usize;
            after=if kind==2 {
                edit(&after,&ops[i].1).map_err(|m|refuse(path,m))?
            }else{
                restore(&after,&restores[i].1).map_err(|m|refuse(path,m.into()))?
            };
        }
        if after!=*before { written.push((path.clone(),after)); }
    }
