    let count=held.len();
    let mut names=b"start".to_vec();
    let mut bytes=Vec::new();
    let (mut desc,mut keys)=(Vec::<u64>::new(),Vec::<u64>::new());
    for ((path,kind,s,m),key) in held.iter().zip(picture_keys) {
        let a=names.len();
        names.extend(path.as_bytes());
        let b=names.len();
        names.extend(s.group.as_deref().unwrap_or("start").as_bytes());
        let start=bytes.len();
        bytes.extend_from_slice(&m.record);
        let joint=keys.len();
        keys.extend(key);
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
        let pool=pools[c]as u64;
        let fault=if pair[1]==u32::MAX{
            bake_issue(9,pair[0],0,pool,manifest.limit as u64,"","","").0
        }else{
            let j=2*pair[1]as usize;
            let g=std::str::from_utf8(&names[groups[j]as usize..groups[j+1]as usize]).unwrap();
            bake_issue(10,pair[0],0,pool,used[j+c]as u64,g,"","").0
        };
        refused.push(fault.at(at("manifest"),0));
    }
    errors.resize(count,0);
    let n=ab_bridge::ab_assign_layers(&desc,&keys,&places,manifest.limit,&mut rows,&mut errors).unwrap()as usize;
    for i in &errors[..n]{
        refused.push(bake_issue(11,0,0,0,0,"","","").0.at(at(&held[*i as usize].0),0));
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
    let mut labels=vec![];
    let mut bounds=vec![0];
    let mut limits=vec![];
    for (g,v) in manifest.delivered.map(|v|("",v)).into_iter()
        .chain(manifest.groups.iter().map(|(g,v)|(g.as_str(),*v))){
        labels.extend_from_slice(g.as_bytes());
        bounds.push(labels.len()as u32);
        limits.push(v);
    }
    let mut errors=vec![0;limits.len()*2];
    let n=ab_bridge::ab_deliveries(&costs,&groups,&names,&labels,&bounds,&limits,
        manifest.delivered.is_some(),seeds.has(Seed::BudgetUnchecked),&mut errors).unwrap()as usize;
    for pair in errors[..n].chunks_exact(2){
        let i=pair[0]as u32 as usize;
        let g=std::str::from_utf8(&labels[bounds[i]as usize..bounds[i+1]as usize]).unwrap();
        let fault=bake_issue((pair[0]>>32)as u32,0,0,pair[1],limits[i],g,largest,"").0;
        refused.push(fault.at(at("manifest"),0));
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
    let mut indices=vec![0;raw.len()/4];
    assert_eq!(ab_bridge::ab_order_rows(&raw,4,true,&mut indices,&mut vec![0;raw.len()/4]).unwrap(),0);
    let variants=indices.iter().flat_map(|i|&raw[*i as usize*4..][..4]).copied().collect::<Vec<_>>();
    let write=|dst:&mut[u8]|ab_bridge::ga_write_catalogue(manifest.layer,pools[0],pools[1],&sorted,&rects,&variants,dst).unwrap();
    let mut catalogue=vec![0;write(&mut [])as usize];
    assert_eq!(write(&mut catalogue)as usize,catalogue.len());
    let mut requests=vec![];
    for a in &inputs.declared{
        let p=names.len();
        names.extend(a.path.as_bytes());
        let mask=a.facts.iter().fold(0,|mask,name|ab_bridge::ab_fact_bits(mask,a.code,name.as_bytes()).unwrap());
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
