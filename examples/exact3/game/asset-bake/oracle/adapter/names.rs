    for a in &inputs.declared {
        for f in &a.facts {
            let code=ab_bridge::ab_fact_for(a.kind as u32,a.code,f.as_bytes()).unwrap();
            if code!=0 {
                let fault=name_error(8+code,kind(a.kind),0,f,"")
                    .nearest(near(f,&mut FACT_NAMES.iter().copied()));
                refused.push(fault.at(a.file.clone(),a.line));
            }
        }
    }
    let (keys,requests)={
        let (mut buf,mut rows)=(Vec::new(),Vec::new());
        for n in &names {
            let i=buf.len();
            buf.extend(n.text.as_bytes());
            rows.extend([i as u32,buf.len() as u32,n.kind as u32,n.code as u32]);
        }
        (buf,rows)
    };
    let (mut settings,mut rects,mut offsets)=(Vec::new(),Vec::new(),vec![0]);
    for slot in &set.values {
        let first=offsets.len()-1;
        let mut whole=false;
        if let Some((s,_))=slot {
            whole=s.whole.is_some();
            for r in &s.rects {
                rects.extend(r.0.as_bytes());
                offsets.push(rects.len() as u32);
            }
        }
        settings.extend([whole as u32,first as u32,(offsets.len()-1-first) as u32]);
    }
    let flags=[Seed::MissingUnchecked,Seed::KindUnchecked,Seed::WholeUnchecked,Seed::IdsUnchecked,Seed::RectUnchecked]
        .into_iter().enumerate().fold(0,|v,(i,s)|v|((seeds.has(s) as u32)<<i));
    let mut errors=vec![0;names.len()*5];
    let end=ab_bridge::ab_admit_names(&keys,&requests,flags,&index.names,&index.rows,&index.assets,
        &settings,&rects,&offsets,&mut errors).unwrap();
    for e in errors[..end as usize].chunks_exact(5) {
        let n=&names[e[0] as usize];
        let path=&n.text[..e[3] as usize];
        let setting=set.values.get(e[2] as usize).and_then(Option::as_ref);
        let report=|key:&str,arg:&str|name_error(e[1],n.kind,e[4],key,arg);
        let fault=match e[1] {
            1=>report(path,root).nearest(near(path,&mut assets.keys().copied())),
            3=>report(path,setting.unwrap().0.whole.unwrap()),
            6=>{
                let (s,file)=setting.unwrap();
                refused.push(report(&s.rects[e[4] as usize].0,"").at(file,0));
                continue
            }
            7|8=>{
                let rect=&n.text[path.len()+1..];
                let mut options=setting.into_iter().flat_map(|(s,_)|s.rects.iter().map(|r|r.0.as_str()));
                report(path,rect).nearest(near(rect,&mut options))
            }
            _=>report(path,""),
        };
        refused.push(fault.at(n.file,n.line));
    }
