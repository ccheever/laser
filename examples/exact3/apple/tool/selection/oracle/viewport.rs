fn viewport_record(p: &Plan) {
    let v=views::project(p);
    let (resources,fields)=views::resources(p);
    let reads=std::cell::RefCell::new(Vec::new());
    style_reads(p,|id,code,s| {
        reads.borrow_mut().push((id,code.offset,code.len,hex(s.as_bytes())));
        false
    });
    let first=std::cell::Cell::new(0);
    let stopped=style_reads(p,|_,_,_| {
        first.set(first.get()+1);
        true
    });
    println!("{}", json!({"viewport_rows":resources,"fields":fields,"events":hex(&v.events),
        "bindings":hex(&v.bindings),"code":hex(&p.code),"spans":hex(&v.spans),"text":hex(&v.text),
        "headers":views::headers(p),"splits":p.route_splits.len(),"reads":reads.into_inner(),
        "first":[stopped,first.get()],"prefs":selection::viewport_preferences(p),
        "fold":selection::fold_env(p),"sdui":sdui(p)}));
}

fn viewport_cases(bound: &Plan) {
    use exact_plan::{BindingsRow,Code,StrId,TypeKind,FetchPartsRow};
    fn add(p:&mut Plan,word:&str)->StrId {
        let id=StrId(p.strings.len() as u32);
        p.strings.push(word);
        id
    }
    let mut p=include!("at_viewport_inputs.in");
    let ty=p.resources[0].ty.0 as usize;
    let idx=p.types[ty].fields.start as usize;
    let source=p.resources[0].source;
    let other=add(&mut p,"exactviewport");
    for name in ["prefersReducedMotion","prefersReducedTransparency","prefersContrast","prefersColorScheme",
                 "horizontalViewportSegments","verticalViewportSegments","devicePosture","segments","safeAreaTop",
                 "safeAreaRight","safeAreaBottom","safeAreaLeft","keyboardHeight","segmentsX","keyboardheight"] {
        let id=add(&mut p,name);
        p.fields[idx].name=id;
        for kind in [TypeKind::Record,TypeKind::List,TypeKind::Option] {
            p.types[ty].kind=kind;
            p.resources[0].source=source;
            viewport_record(&p);
        }
        p.types[ty].kind=TypeKind::Record;
        p.resources[0].source=other;
        viewport_record(&p);
    }
    let field=p.fields[idx].clone();
    p.fields.push(field);
    p.fields[idx].name=other;
    p.types[ty].fields.start=p.fields.len() as u32-2;
    p.types[ty].fields.len=2;
    let last=add(&mut p,"devicePosture");
    p.fields.last_mut().unwrap().name=last;
    p.resources.push(p.resources[0].clone());
    p.resources[1].source=source;
    viewport_record(&p);
    p.fields.last_mut().unwrap().name=add(&mut p,"prefersContrast");
    viewport_record(&p);
    for path in ["apps/notes/assistant.contract","apps/hello/app.contract","apps/notes/app.contract"] {
        viewport_record(&contract::compile_path(&exact_apple_tool::root().join(path)).unwrap());
    }
    for body in ["widget-surface","text \"plain\""] {
        viewport_record(&contract::compile(&format!("component App\n  view\n    {body}\n")).unwrap());
    }
    // Three resource rows force a complete no-match scan.
    p.resources[1].source=other;
    p.resources.push(p.resources[0].clone());
    viewport_record(&p);
    let [reply,_,_]=include!("at_link_plans.in");
    let mut remote=Plan::decode(&reply).unwrap();
    let valid="application/vnd.exact.x3rs+bin";
    let mut f=remote.fetches[0].clone();
    f.headers.start=0;f.headers.len=2;
    remote.fetches=vec![f];
    for (k,v) in [("Accept",valid),("AcCePt",valid),("other",valid),("accept","APPLICATION/vnd.exact.x3rs+bin"),
                  ("Accept","application/vnd.exact.x3rs+bin "),(" Accept",valid),("Accept",""),("","")] {
        let name=add(&mut remote,k);
        let value=add(&mut remote,v);
        remote.fetch_parts=vec![FetchPartsRow{name:value,value:name},FetchPartsRow{name,value}];
        viewport_record(&remote);
        remote.fetch_parts[0].value=value;
        viewport_record(&remote);
    }
    let mut p=bound.clone();
    let b=p.bindings.get(0).unwrap();
    let none=add(&mut p,"other");
    let literal=|p:&mut Plan,bytes:&[u8]| {
        let offset=p.code.len() as u32;
        p.code.to_mut().extend_from_slice(bytes);
        Code{offset,len:bytes.len() as u32}
    };
    let skip=literal(&mut p,&[255]);
    let pad=BindingsRow{kind:BindingKind::Prop,id:0,expr:skip,..b};
    for name in ["viewport-segment-","env(-exact-","-exact-safe-area-corners-inset-","-exact-layout-margins-inset-",
                 "-exact-layout-margins-corners-inset-","-exact-readable-content-inset-","-exact-readable-content-corners-inset-",
                 "viewport-segment","ENV(-exact-","env(-exact","é viewport-segment-width 0","remote-surface","WIDGET-SURFACE",
                 "before\tREMOTE-surface\nafter","widget-surfaceX","remote-surface\u{b}abc","", "other"] {
        let id=add(&mut p,name);
        let expr=literal(&mut p,&[&[2][..],&id.0.to_le_bytes(),&[40]].concat());
        for (kind,prop) in [(BindingKind::Style,33),(BindingKind::Prop,33),(BindingKind::Prop,32),(BindingKind::Prop,34)] {
            *p.bindings.to_mut()=vec![pad,BindingsRow{kind,id:prop,expr,..b}];
            viewport_record(&p);
        }
    }
    let id=add(&mut p,"-exact-readable-content-inset-");
    let word=[&[2][..],&id.0.to_le_bytes()].concat();
    let first=[&[2][..],&none.0.to_le_bytes()].concat();
    let send=[&[41,1,2,3,4][..],&id.0.to_le_bytes(),&[0,0]].concat();
    let emit=[&[35][..],&none.0.to_le_bytes(),&[2,1]].concat();
    for bytes in [vec![],vec![255],vec![61],vec![2],vec![2,1,2,3],word.clone(),send.clone(),send[..9].to_vec(),emit.clone(),
                  [first.clone(),send.clone(),emit.clone(),word.clone()].concat(),[vec![255],word.clone()].concat(),
                  [vec![1,2,0,2,2,2,2,2,2,2,2,40],word].concat()] {
        let expr=literal(&mut p,&bytes);
        *p.bindings.to_mut()=vec![pad,BindingsRow{kind:BindingKind::Style,id:91,expr,..b}];
        viewport_record(&p);
        *p.bindings.to_mut()=vec![pad,BindingsRow{kind:BindingKind::Prop,id:33,expr,..b}];
        viewport_record(&p);
    }
}
