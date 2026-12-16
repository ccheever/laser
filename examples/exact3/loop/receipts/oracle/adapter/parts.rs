fn port_parts(
    inputs: &Inputs, names: Vec<&String>, units: &Units, unit: &Unit,
    packages: &BTreeSet<&str>, declared: &[&String], common: &BTreeSet<String>,
    prose: &impl Fn(&str) -> bool,
) -> Result<Vec<String>, String> {
    let mut text=Text::default();
    let mut rows=Vec::new();
    for &path in &names {
        let e=&inputs.entries[path];
        rows.extend(text.words([path.as_str(),&e[0],&e[1],&e[2],&e[3]]));
        let hit=port_reads(unit,path,declared,units.owner(path).is_some_and(|o| packages.contains(o)),
                           common.contains(path),inputs.ignored.contains(path),true);
        for pair in e[..4].chunks(2) {
            let reading=if partial(path) { inputs.reading(units,unit,path,pair,prose) } else { None };
            rows.push(text.optional(reading));
        }
        let (target,error)=match inputs.ignored_links.get(path) {
            None=>(u64::MAX,0),
            Some(Ok(target))=>(text.put(target),0),
            Some(Err(e))=>(text.put(e),2),
        };
        rows.extend([target,error | hit as u64]);
    }
    let mut tmp=vec![0;128];
    let mut spans=vec![0;1+names.len()*2];
    let mut dst=vec![0;text.0.len()];
    loop {
        let code=ffi::lo_receipts_parts(unit.id.as_bytes(),&rows,&text.0,&mut tmp,&mut spans,&mut dst).unwrap();
        let n=(code & 0x0fff_ffff_ffff_ffff) as usize;
        assert!(n<=u32::MAX as usize);
        match code>>60 {
            1=>tmp.resize(n,0),
            0|2 if n>dst.len()=>dst.resize(n,0),
            2=>return Err(std::str::from_utf8(&dst[..n]).unwrap().to_owned()),
            0=>{
                let output=Text(dst);
                return Ok(spans[1..][..spans[0] as usize].iter().map(|&word|output.get(word).to_owned()).collect())
            }
            _=>panic!("receipt projection rejected {code:x}"),
        }
    }
}

fn port_declarations<'a>(unit:&Unit, rows:&'a [(String,toml::Value)]) -> impl Iterator<Item=&'a (String,toml::Value)> {
    let mut text=Text::default();
    let mut signatures=Vec::new();
    for row in std::iter::once(unit.copy_signature()).chain(rows.iter().map(|(_,v)|crate::units::copy_signature(v))) {
        signatures.extend(row.into_iter().map(|s|s.map_or(u64::MAX,|s|text.put(s))));
    }
    let mut indices=vec![0;rows.len()];
    let n=ffi::lo_receipts_declarations(&signatures,&text.0,&mut indices).unwrap();
    assert!(n<=indices.len() as u64);
    indices.into_iter().take(n as usize).map(|i|&rows[i as usize])
}

fn port_listing(inputs:&mut Inputs, root:&Path, side:usize, listing:&str, deadline:Instant,
                work:&crate::work::Work) -> Result<(),String> {
    let mut cursor=0;
    let mut result=[0;5];
    let field=|w:u64| {
        let start=(w>>32) as usize;
        &listing[start..start+w as u32 as usize]
    };
    loop {
        match ffi::lo_receipts_listing(side as u32,cursor,listing.as_bytes(),&mut result).unwrap() {
            0=>return Ok(()),
            1=>{},
            2=>return Err("invalid git ls-tree entry".into()),
            3=>return Err("invalid git ls-tree header".into()),
            _=>unreachable!(),
        }
        cursor=u32::try_from(result[0]).unwrap();
        let path=field(result[1]);
        let oid=field(result[2]);
        if result[4]!=0 {inputs.load_control(root,path,oid,deadline,work)?;}
        let e=inputs.entries.entry(path.into()).or_insert_with(||std::array::from_fn(|_|"absent".to_owned()));
        e[side*2]=oid.into();
        e[side*2+1]=field(result[3]).into();
    }
}

fn port_order(values:&[&str], unique:bool)->Vec<u32> {
    let mut text=Text::default();
    let words=text.words(values.iter().copied());
    let mut index=vec![0;values.len()];
    let n=ffi::lo_receipts_order(unique,&words,&text.0,&mut index).unwrap();
    assert!(n<=index.len() as u64);
    index.truncate(n as usize);
    index
}

fn port_candidates<'a>(inputs:&'a Inputs, common:&BTreeSet<String>, whole:bool,
                       prefixes:impl Iterator<Item=&'a str>)->Vec<&'a String> {
    let mut text=Text::default();
    let prefixes=text.words(prefixes);
    let mut entries=Vec::new();
    let names:Vec<_>=inputs.entries.keys().collect();
    for name in &names {
        entries.extend([text.put(name),common.contains(*name) as u64]);
    }
    let mut indices=vec![0;names.len()];
    let n=ffi::lo_receipts_candidates(whole,&entries,&prefixes,&text.0,&mut indices).unwrap();
    indices[..n as usize].iter().map(|&i|names[i as usize]).collect()
}
