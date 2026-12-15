    let (mut restores, mut line, mut lines, mut last)=(0,0,0,0);
    if let [exact_forma::Op::Restore { line: l, lines: text, .. }]=edited.inverse.as_slice() {
        restores=1;
        line=*l;
        lines=text.len() as u32;
        last=text.last().map_or(0,|s|s.len() as u32);
    }
    let mut extent=[0;4];
    let change=crate::k::ios_change(before.as_bytes(),edited.text.as_bytes(),
        restores,line,lines,last,&mut extent).unwrap();
    let changed=match change {
        0=>None,
        1|2=>Some(BuildInput{
            file:design.strip_prefix(source.parent().expect("app directory"))
                .unwrap_or(&design).to_string_lossy().into_owned(),
            range:(change==2).then_some(extent)
        }),
        _=>return Err("invalid design edit extent".into())
    };
    if crate::k::ios_prepare(true,false,false,false,fold.tokens==previous.tokens,false,2).unwrap()==0 {
        return Ok((edited.text,None,changed));
    }
    let mut input=fs::read(bundle.join("hello.plan")).map_err(|e|e.to_string())?;
    let size=u32::try_from(input.len()).map_err(|_|"oversize plan")?;
    let mut theme=vec![0;input.len()];
    let count=crate::plan_abi::ios_plan(&input,size,false,&mut theme,&[],&[],&mut [],&mut []).unwrap();
    if count<0 {
        return Err(match Plan::decode(&input) {
            Err(e)=>e.to_string(),Ok(_)=>"K refused a valid launched plan".into()
        })
    }
    theme.truncate(count as usize*5);
    let mut store=vec![];
    let (mut rows,mut tokens,mut old)=(vec![],vec![],vec![]);
    let mut span=|text:&str,dst:&mut Vec<u32>| {
        dst.extend([u32::try_from(store.len()).unwrap(),u32::try_from(text.len()).unwrap()]);
        store.extend_from_slice(text.as_bytes());
    };
    for row in theme.chunks_exact(5) {
        let lo=row[0] as usize;
        span(std::str::from_utf8(&input[lo..lo+row[1] as usize]).unwrap(),&mut rows);
        rows.extend([row[2],row[3]]);
    }
    for t in &fold.tokens {
        span(&t.name,&mut tokens);
        tokens.extend([u32::from(t.fixed),u32::from(t.kind==exact_forma::Kind::Color)]);
    }
    for t in &previous.tokens { span(&t.name,&mut old); }
    let mut pairs=vec![0;rows.len()/2];
    match crate::k::ios_fold(fold.tuples as u64,&store,&rows,&tokens,&old,&mut pairs).unwrap(){
        0=>return Ok((edited.text,None,changed)),
        1=>{},
        _=>return Err("invalid theme projection".into()),
    }
    let mut entries=vec![];
    let mut css=vec![];
    store.clear();
    for (row,pair) in theme.chunks_exact(5).zip(pairs.chunks_exact(2)) {
        let token=&fold.tokens[pair[0] as usize];
        let differs=previous.tokens.get(pair[1] as usize).is_none_or(|old|old.values!=token.values);
        let value=token.values[0].css();
        entries.extend([row[4],store.len() as u32,value.len() as u32,u32::from(differs)]);
        store.extend_from_slice(value.as_bytes());
        css.push(value);
    }
    let mut order=vec![0;css.len()];
    let n=crate::k::ios_values(&store,&entries,&mut order).unwrap();
    if n==0 {return Ok((edited.text,None,changed))}
    order.truncate(n.try_into().map_err(|_|"invalid theme order")?);
    let mut scratch=vec![0;input.len()];
    input.extend_from_slice(&store);
    let mut encoded=vec![0;input.len()];
    loop {
        match crate::plan_abi::ios_plan(&input,size,true,&mut [],&entries,&order,&mut scratch,&mut encoded).unwrap(){
            -2=>encoded.resize(encoded.len()*2,0),
            -1=>return Err("invalid plan candidate".into()),
            0=>return Ok((edited.text,None,changed)),
            bytes=>{
                encoded.truncate(bytes.try_into().unwrap());
                return Ok((edited.text,Some(encoded),changed))
            }
        }
    }
