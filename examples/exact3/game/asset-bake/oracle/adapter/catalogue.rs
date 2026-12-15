    let count=held.len();
    let mut names=b"start".to_vec();
    let mut bytes=Vec::new();
    let (mut desc,mut keys)=(Vec::<u64>::new(),Vec::<u64>::new());
    for (path,kind,s,m) in &held {
        let a=names.len();
        names.extend(path.as_bytes());
        let b=names.len();
        names.extend(s.group.as_deref().unwrap_or("start").as_bytes());
        let start=bytes.len();
        bytes.extend_from_slice(&m.record);
        let joint=keys.len();
        if let Some(key)=picture_joint_keys.get(&fnv1a(path.as_bytes())){
            for (enc,id) in key{keys.extend([*enc as u64,*id]);}
        }
        let [cols,rows]=s.grid.unwrap_or([1,1]);
        desc.extend([a as u64,b as u64,names.len()as u64,*kind as u64,m.digest,start as u64,bytes.len()as u64,
            s.whole.is_some()as u64,s.keepers.unwrap_or(1)as u64,cols as u64,rows as u64,m.source[0]as u64,m.source[1]as u64,
            joint as u64,keys.len()as u64]);
    }
    let mut state=[0;5];
    let mut groups=vec![0;2*(count+1)];
    let mut rows=vec![0;count*17];
    let mut items=vec![0;count*5];
    assert_eq!(ab_bridge::ab_inventory(&names,&bytes,&desc,&mut groups,&mut rows,&mut items,&mut state).unwrap(),0);
    let group_count=state[0]as usize;
    let n=state[1]as usize;
    groups.truncate(group_count*2);
    items.truncate(n*5);
    let mut order=vec![0;count];
    let mut temp=vec![0;count];
    let mut places=vec![0;3*n];
    let mut used=vec![0;groups.len()];
    assert!(ab_bridge::ab_place(&items,manifest.layer,seeds.has(Seed::GroupsShareLayers),&mut order,&mut temp,&mut places,&mut used).unwrap());
    let mut pools=[0;2];
    let mut errors=vec![0;groups.len()*2+4];
    let n=ab_bridge::ab_pools(&used,manifest.pool.unwrap_or(0),manifest.limit,manifest.pool.is_some(),
        seeds.has(Seed::PoolUnchecked),&mut pools,&mut errors).unwrap()as usize;
    for pair in errors[..n].chunks_exact(2){
        let c=pair[0]as usize;
        let class=["nearest","linear"][c];
        let pool=pools[c];
        let limit=manifest.limit;
        let (why,fix)=if pair[1]==u32::MAX{
            (format!("a pool of {pool} layers for the {class} array is more than the {limit} the game's targets allow (`limit {limit}`)"),
                "write a smaller `pool`, or use fewer layers")
        }else{
            let j=2*pair[1]as usize;
            let g=std::str::from_utf8(&names[groups[j]as usize..groups[j+1]as usize]).unwrap();
            (format!("group `{g}` takes {} layers of the {class} array, more than its pool of {pool} (`pool {pool}`)",used[j+c]),
                "write a larger `pool` in the manifest, or move pictures to another group")
        };
        refused.push(Fault::new("A-budget",why,fix).at(at("manifest"),0));
    }
    errors.resize(count,0);
    let n=ab_bridge::ab_assign_layers(&desc,&keys,&places,manifest.limit,&mut rows,&mut errors).unwrap()as usize;
    for i in &errors[..n]{
        refused.push(Fault::new("A-budget","model picture layers exceed the target limit".into(),"use fewer pictures or raise the manifest limit")
            .at(at(&held[*i as usize].0),0));
    }
    let mut costs=vec![0;4*(group_count+4)];
    let mut top=[0;3];
    assert_eq!(ab_bridge::ab_ledger(&desc,&rows,&names,&bytes,&groups,&used,manifest.layer,seeds.has(Seed::KeepersOnce),
        &mut costs,&mut vec![0;count],&mut top).unwrap(),0);
    let mut offsets=[0;2];
    let mut rank=vec![0;group_count+4];
    let mut text=vec![];
    loop{
        let size=ab_bridge::ab_ledger_text(&desc,&costs,&names,&groups,&top,&mut rank,&mut offsets,&mut text).unwrap()as usize;
        if size<=text.len(){text.truncate(size);break;}
        text.resize(size,0);
    }
    let ledger=String::from_utf8(text).unwrap();
    let largest=&ledger[offsets[0]as usize..offsets[1]as usize];
    for (what,budget,whole) in manifest.delivered.map(|v|("the whole".to_string(),v,true)).into_iter()
        .chain(manifest.groups.iter().map(|(g,v)|(format!("group `{g}`"),*v,false))){
        let g=what.trim_start_matches("group `").trim_end_matches('`');
        let mut value=[0u64];
        if ab_bridge::ab_over_budget(&costs,&groups,&names,g.as_bytes(),whole,budget,seeds.has(Seed::BudgetUnchecked),&mut value).unwrap(){
            let why=format!("{what} delivers {} bytes, over its budget of {budget}; the largest records: {largest}",value[0]);
            refused.push(Fault::new("A-budget",why,"make the largest records smaller, or raise the budget").at(at("manifest"),0));
        }
    }
    if !refused.is_empty(){return Err(refused);}
    let mut sorted=vec![0;rows.len()];
    let mut rects=vec![0;state[2]as usize*8];
    assert_eq!(ab_bridge::ab_order_rows(&rows,17,false,&mut order,&mut temp).unwrap(),0);
    assert_eq!(ab_bridge::ab_order_catalogue(&bytes,&desc,&rows,&order,&mut sorted,&mut rects).unwrap(),state[2]);
    let mut paths=Vec::new();
    let length=ab_bridge::ab_paths(&names,&desc,&sorted,&order,&groups,&mut paths).unwrap();
    paths.resize(length as usize,0);
    assert_eq!(ab_bridge::ab_paths(&names,&desc,&sorted,&order,&groups,&mut paths).unwrap(),length);
    let paths=String::from_utf8(paths).unwrap();
    let raw=extra_variants.iter().flat_map(|v|[v.handle,v.digest,v.bytes as u64,v.encoding as u64]).collect::<Vec<_>>();
    let mut indices=vec![0;extra_variants.len()];
    assert_eq!(ab_bridge::ab_order_rows(&raw,4,true,&mut indices,&mut vec![0;extra_variants.len()]).unwrap(),0);
    let variants=indices.iter().flat_map(|i|&raw[*i as usize*4..][..4]).copied().collect::<Vec<_>>();
    let write=|dst:&mut[u8]|ab_bridge::ga_write_catalogue(manifest.layer,pools[0],pools[1],&sorted,&rects,&variants,dst).unwrap();
    let mut catalogue=vec![0;write(&mut [])as usize];
    assert_eq!(write(&mut catalogue)as usize,catalogue.len());
    let mut requests=vec![];
    for a in &inputs.declared{
        let p=names.len();
        names.extend(a.path.as_bytes());
        let mut mask=0;
        if !a.code{
            for name in &a.facts{mask|=1<<FACT_NAMES.iter().position(|n|n==name).expect("checked");}
        }
        requests.extend([p as u32,names.len()as u32,mask]);
    }
    let mut facts=vec![0;4+25*count];
    let n=ab_bridge::ab_facts(&names,&bytes,&desc,&requests,inputs.hz,seeds.has(Seed::FirstFactsRow),seeds.has(Seed::DigestInFacts),
        &mut vec![0;count*6],&mut facts).unwrap()as usize;
    assert!(n>0);
    facts.truncate(n);
    let pool=held.iter().map(|h|(h.3.digest,h.3.record.clone())).chain(extra_records).collect::<Vec<_>>();
    let ids=pool.iter().map(|r|r.0).collect::<Vec<_>>();
    order.resize(ids.len(),0);
    temp.resize(ids.len(),0);
    let n=ab_bridge::ab_distinct(&ids,&mut order,&mut temp).unwrap()as usize;
    let records=order[..n].iter().map(|i|pool[*i as usize].clone()).collect();
