fn shared_cases(i:usize,r:u64,span:Span) {
    let absent=u32::MAX;
    let mut plan=fixture();
    let slot=["#locale","#format","#bad",""][i%4];
    let name=if i%3==1 {"@data"} else {"@data_x"};
    let start=plan.strings.len() as u32;
    plan.strings.push(slot);
    plan.strings.push(name);
    plan.slots[0].name=StrId(start);
    let code=plan.slots[0].init;
    plan.derives.push(exact_plan::DerivesRow{name:StrId(start+1),ty:plan.slots[0].ty,
        body:code,owner:None,unsettled:false});
    let mut reference=pinned::PureAssertScope::new(&plan);
    let mut memo=[0;5];
    let mut reply=[0;2];
    let pc=r as u32;
    let mut request=|op,bytes:&[u8],ok| {
        assert!(k::cli_constant(op,0,0,pc,bytes,ok,&mut memo,&mut reply).unwrap());
        reply
    };
    assert_eq!(request(0,b"",true),[0,0]);
    let expected=reference.slot(SlotsId(0),pc as usize);
    assert_eq!(request(1,slot.as_bytes(),true),if expected.is_ok(){[4,0]}else{[1,pc]});
    let mut values=loaned::Payloads::new(1);
    for attempt in 0..2 {
        let expected=reference.derive(0,pc as usize);
        let hit=request(2,b"",true);
        if attempt==0 || expected.is_err() {
            assert_eq!(hit,[2,absent]);
            let call=request(3,name.as_bytes(),true);
            if expected.is_err() {assert_eq!(call,[1,pc]);continue}
            assert_eq!(call,[4,0]);
            assert_eq!(request(4,b"",false),[1,pc]);
            assert_eq!(request(2,b"",true),[2,absent]);
            let id=request(4,b"",true);
            assert_eq!(id,[0,0]);
            let steps=lower(plan.code(plan.derives[call[1] as usize].body)).unwrap();
            let value=run(&steps,&plan,&mut pinned::PureAssertScope::new(&plan)).unwrap();
            values.put(id[1],&value);
        } else {assert_eq!(hit,[0,0])}
        assert_eq!(prefix(&values.get(0).unwrap()),prefix(&expected.unwrap()));
    }

    let paths=pinned::Paths{paths:(0..3).map(|k|format!("unit_{k}").into()).collect()};
    let key=(r%2) as usize;
    let text=format!("source {i}");
    let overlay=pinned::Overlays{contract_overlays:[key,0].into_iter()
        .map(|j|(paths.paths[j].clone(),std::sync::Arc::from(text.as_str()))).collect()};
    let mut held=[0;5];
    if key!=0 {assert!(k::cli_query_overlay(4,1,0,0,&mut held).unwrap());}
    for op in [5,9] {
        assert!(k::cli_query_overlay(op,key as u32,0,0,&mut held).unwrap());
        assert_eq!(held[4],1+key as u32);
        for &id in &held[..held[4] as usize] {
            assert_eq!(overlay.held_contract_text(&paths.paths[id as usize]).unwrap(),[&text][held[3] as usize].as_str());
        }
    }

    let mut error=assert_err("assert-eval","error",span);
    error.file=Some(std::path::PathBuf::from("previous").into());
    let a=(r%3) as u32;
    let b=(r.rotate_left(9)%3) as u32;
    error.span.source_id=a;
    let mut other=span;
    other.source_id=b;
    let explicit=i%2==1;
    error.related=vec![contract::RelatedLocation{span:other,file:explicit.then(||"elsewhere".into()),note:"note".into()}].into();
    let expected=paths.resolve(error);
    let mut files=[absent;2];
    assert!(k::cli_query_sources(1,0,&[0,1,2],&[a,3,b,if explicit {4}else{absent}],&mut files).unwrap());
    assert_eq!(paths.paths[files[0] as usize],*expected.file.unwrap());
    let related=if files[1]==4 {"elsewhere".into()}else{paths.paths[files[1] as usize].clone()};
    assert_eq!(Some(related),expected.related[0].file);
    let mut pages=[0;12];
    let mut headers=[0;12];
    for j in 0..2u32 {
        assert!(k::cli_report(2,j,j+5,j,2,&mut pages).unwrap());
        assert_eq!(&pages[j as usize*6..][..6],&[2,j,j,j+5,absent,0]);
        assert!(k::cli_report(1,1+j,j+7,j,2,&mut headers).unwrap());
        assert_eq!(&headers[j as usize*6..][..6],&[1,1+j,j,j+7,absent,0]);
    }
}
