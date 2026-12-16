    // The planner only observes byte equality and the .contract suffix.
    // Intern large tables with bounded raw-byte loans, keeping each original
    // path and ordinal available for diagnostics, writes and overlays.
    const CHUNK:usize=65536;
    let inputs=snap.iter().map(|(p,..)|(p.as_bytes(),0))
        .chain(ops.iter().map(|(p,op)|(p.as_bytes(),op.ids[3])))
        .chain(restores.iter().map(|(p,_)|(p.as_bytes(),3)));
    let compact=inputs.clone().fold(0usize,|n,(p,_)|n.saturating_add(p.len()))>CHUNK;
    let piece=|a:&[u8],b:&[u8]|crate::fe::cli_fe_plan_piece(a,b)
        .map_err(|e|json!({"message":format!("path fragment: {e:?}")}));
    let word=|n:usize|u32::try_from(n).map_err(|_|json!({"message":"too many path records"}));
    let mut keys:Vec<&[u8]>=Vec::new();
    let (mut paths,mut rows)=(Vec::new(),Vec::new());
    for (path,tag) in inputs {
        let key;
        let bytes=if compact {
            let mut id=keys.len();
            'lookup: for (i,k) in keys.iter().enumerate() {
                if path.len()!=k.len(){continue}
                for (a,b) in path.chunks(CHUNK).zip(k.chunks(CHUNK)){
                    if !piece(a,b)?{continue 'lookup}
                }
                id=i;
                break
            }
            if id==keys.len(){keys.push(path)}
            let suffix=&path[path.len().saturating_sub(9)..];
            key=if piece(suffix,b".contract")?{format!("{id}.contract")}else{id.to_string()};
            key.as_bytes()
        }else{path};
        rows.extend([tag,word(paths.len())?,word(bytes.len())?]);
        paths.extend_from_slice(bytes);
    }
    word(rows.len())?;
    word(paths.len())?;
    let (files,edits)=(word(snap.len())?,word(ops.len())?);
    let bytes=crate::fe_packet::try_write(rows.len(),|dst|crate::fe::cli_edit_plan(
        &paths,&rows,files,edits,dst)).map_err(|message|json!({"message":message}))?;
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
            let WireOp::SetRowAt(r)=ops[steps.word() as usize].1.wire() else{unreachable!()};
            placed.push(r);
        }
        if !placed.is_empty(){
            after=crate::forma_rows::splice(&after,&placed.iter().collect::<Vec<_>>())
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
