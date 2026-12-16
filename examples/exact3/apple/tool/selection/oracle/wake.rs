// Keep the original plan and each code unit in storage order. Only
// encoded fixtures run the byte-level entry point. Other cases vary the
// typed projection with valid operand ranges but synthetic kind changes.
fn wake_record(p:&Plan,encoded:bool) {
    if !encoded {hint_record(p);}
    let v=views::project(p);
    let t=views::bytecode::Tables::new(p);
    let sources=encoded.then(|| {
        typed_case(p,None);
        let data=p.encode();
        let names=app_sources(&data).unwrap();
        let result=required_links(&data);
        let message=result.as_ref().err().map(|e|e.to_string()).unwrap_or_default();
        let links=result.map(link_words).ok();
        let registry=swift_registry(&data);
        let rejected=registry.as_ref().err().map(|e|e.to_string()).unwrap_or_default();
        let ((header,source),router)=registry.unwrap_or_default();
        println!("{}",json!({"wire":hex(&data),"sources":names,"scratch":t.p.len(),
            "links":links,"span_bytes":v.spans.len(),
            "wire_header":header,"wire_swift":source,"wire_router":router,
            "capacity":1+p.sources.len()}));
        assert_eq!(message,"");
        assert_eq!(rejected,"");
        names
    });
    println!("{}",json!({"wake_rows":t.p,"names":hex(&t.text),"nodes":hex(&v.nodes),
        "bindings":hex(&v.bindings),"derives":v.derives,"code":hex(&p.code),
        "spans":hex(&v.spans),"text":hex(&v.text),"clock":selection::clock(p),
        "haptics":press_haptics(p),"app_sources":sources}));
}

fn wake_cases(bound:&Plan) {
    use exact_plan::{BindingsRow,Code};
    for (label,source,_) in include!("at_suspension.in") {
        let p=contract::compile(source).unwrap();
        wake_record(&p,true);
        record(&format!("scene-suspension-{label}"),&p);
        // Match required_links and swift's public byte input. The plan
        // decoder is upstream. Replay all eleven link columns and the
        // complete output strings, including the pinned missing row.
        let bytes=p.encode();
        let decoded=Plan::decode(&bytes).unwrap();
        let p=&decoded;
        let mut units=Vec::new();
        p.each_code(&mut |c|units.push(c));
        let account=p.needs_account_classification();
        link_record(&format!("suspension-{label}"),p,&units,false,account);
        let required=scan_required_links(p,false,||account,|f|p.each_code(f));
        let ((header,swift),present)=registry(p,&required,Registry::Ordinary).unwrap();
        let v=views::project(p);
        println!("{}",json!({"suspension":label,"registry_case":required_rows(&required),
            "grid":hex(&v.bindings),"router":required.router.is_some(),"present":present,
            "kind":0,"clock":0,"account":false,"accessible":selection::accessibility(p),
            "borders":header.contains("exact_links_border_grid("),
            "header":header,"swift":swift,"error":""}));
    }
    for app in ["apple-fields","apple-list","notes","apple-navigation"] {
        let path=exact_apple_tool::root().join(format!("apps/{app}/app.contract"));
        wake_record(&contract::compile_path(&path).unwrap(),true);
    }
    for (path,clock) in include!("at_clocks.in").into_iter().zip([false,false,true,true]) {
        let plan=contract::compile_path(std::path::Path::new(path)).unwrap();
        // Emit the observed value before checking the fixture. A
        // disabled adapter must disagree with the recorded vector.
        wake_record(&plan,true);
        assert_eq!(selection::clock(&plan),clock,"{path}");
    }
    // Replay the selection inputs even if an ignored archive test
    // stops in a toolchain step before it calls the row emitter.
    let root=exact_apple_tool::root();
    let hello=contract::compile_path(&root.join("apps/hello/app.contract")).unwrap().encode();
    for bytes in std::iter::once(hello).chain(include!("at_link_plans.in")) {
        let rows=required_rows(&required_links(&bytes).unwrap());
        registry_record(&rows,false,0,0,false,false);
        wake_record(&Plan::decode(&bytes).unwrap(),true);
    }
    let fixture=root.join("apple/tool/tests/canvas");
    for name in ["resident/app.contract","retired-wake.contract"] {
        wake_record(&contract::compile_path(&fixture.join(name)).unwrap(),true);
    }
    wake_record(&include!("at_credential.in"),true);
    for (k,v) in [("AuThOrIzAtIoN","test"),("cOOkIe","test"),("X-Example","test{secret:ref}"),
                  ("X-Example","{secret:"),("X-Example","{Secret:ref}"),("Cookies","none")] {
        let mut p=include!("at_credential.in");
        let id=p.fetches[0].headers.start as usize;
        p.fetch_parts[id].name=exact_plan::StrId(p.strings.len() as u32);
        p.strings.push(k);
        p.fetch_parts[id].value=exact_plan::StrId(p.strings.len() as u32);
        p.strings.push(v);
        wake_record(&p,true);
    }
    let sources="component App\n  resource x = one() as shape number\n  resource y = two() as shape number\n  view\n    text \"test\"\n";
    wake_record(&contract::compile(sources).unwrap(),true);
    let many=format!("component App\n{}  view\n    text \"many\"\n",
        (0..13).map(|i|format!("  resource x{i} = query{i}() as shape number\n")).collect::<String>());
    wake_record(&contract::compile(&many).unwrap(),true);
    for name in ["exactAccount","exactSignIn","exactSignOut","exactSignOuts"] {
        let mut p=contract::compile(sources).unwrap();
        p.resources[1].source=exact_plan::StrId(p.strings.len() as u32);
        p.strings.push(name);
        wake_record(&p,true);
    }
    // Vary only the provider name of a real zero-argument Send.
    // Keep an unused account spelling in the negative control.
    for (from,to) in [("localSignIn","exactSignIn"),("localSignOut","exactSignOut")] {
        for resource in [false,true] {
            let declaration=if resource {"  resource x = localRead() as shape number\n"} else {""};
            let source=format!("component App:\n{declaration}  mutation attempt as shape number\n  action try\n    send attempt = {from}()\n  view:\n    text \"Hello\"\n");
            let mut plain=contract::compile(&source).unwrap();
            plain.strings.push("exactAccount");
            assert!(!plain.needs_account_classification());
            wake_record(&plain,true);
            let mut bytes=plain.encode();
            let start=bytes.windows(from.len()).position(|s|s==from.as_bytes()).unwrap();
            bytes[start..start+from.len()].copy_from_slice(to.as_bytes());
            let sent=Plan::decode(&bytes).unwrap();
            assert_eq!(sent.needs_account_classification(),resource);
            wake_record(&sent,true);
        }
    }
    let example=contract::compile(sources).unwrap().encode();
    let mut damaged=std::collections::BTreeSet::<Vec<u8>>::new();
    for n in (0..25).chain((25..example.len()).step_by(37)).chain(example.len()-12..example.len()){
        damaged.insert(example[..n].to_vec());
    }
    for i in (0..24).chain((24..example.len()).step_by(17)){
        let mut bad=example.clone();
        bad[i]^=0x80;
        damaged.insert(bad);
    }
    damaged.insert([example.as_slice(),b"tail"].concat());
    for data in damaged {
        if let Err(error)=Plan::decode(&data) {
            let actual=match app_sources(&data) {
                Ok(names)=>format!("unexpected acceptance {names:?}"),
                Err(e)=>e.to_string()
            };
            println!("{}",json!({"wire":hex(&data),"diagnostic":actual,"scratch":256,"capacity":9}));
            assert_eq!(actual,error.to_string());
            let diagnostic=match required_links(&data) {
                Ok(links)=>format!("unexpected links {:?}",link_words(links)),
                Err(e)=>e.to_string(),
            };
            assert_eq!(diagnostic,error.to_string());
            let diagnostic=match swift_registry(&data) {
                Ok(_)=>"unexpected registry".to_owned(),
                Err(e)=>e.to_string(),
            };
            assert_eq!(diagnostic,error.to_string());
        }
    }
    // Exercise both neighbors of the four-word source table.
    let mut music=String::from("component App\n  state playing = false\n");
    for i in 0..4 {
        music.push_str(&format!("  sequence tune{i} when playing\n    play([], bpm=120)\n"));
    }
    music.push_str("  view\n    text \"music\"\n");
    wake_record(&contract::compile(&music).unwrap(),true);
    wake_record(&contract::compile("component App\n  resource x = sample(1, 2, 3, 4) as shape number\n  view\n    text \"test\"\n").unwrap(),true);
    let mut p=bound.clone();
    let mut node=bound.nodes.get(0).unwrap();
    node.parent=None;
    node.arm=None;
    node.bindings.start=1;
    node.bindings.len=2;
    node.handlers.start=0;
    node.handlers.len=0;
    let mut head=node;
    head.node_type=0;
    head.bindings.start=0;
    head.bindings.len=1;
    let mut b=p.bindings.get(0).unwrap();
    b.kind=BindingKind::Style;
    b.id=166;
    let mut words=Vec::new();
    for s in ["none","None","light","button","select","radio","checkbox","press"] {
        let id=p.strings.len() as u32;
        p.strings.push(s);
        let offset=p.code.len() as u32;
        p.code.to_mut().push(2);
        p.code.to_mut().extend(id.to_le_bytes());
        p.code.to_mut().push(40);
        words.push(Code{offset,len:6});
    }
    for bytes in [&[1,0,40][..], &[3,40], &[6,0,0,0,0,40]] {
        let offset=p.code.len() as u32;
        p.code.to_mut().extend_from_slice(bytes);
        words.push(Code{offset,len:bytes.len() as u32});
    }
    let pad=BindingsRow{id:0,expr:words[0],..b};
    for k in [0,1,4,5,6,7,8,9] {
        node.node_type=k;
        *p.nodes.to_mut()=vec![head,node];
        for expr in &words {
            let other=BindingsRow{kind:BindingKind::Prop,id:15,expr:*expr,..b};
            *p.bindings.to_mut()=vec![pad,other,BindingsRow{expr:words[2],..b}];
            wake_record(&p,false);
        }
    }
    node.node_type=1;
    for (event,count,prop) in [(EventKind::Press,1,0),(EventKind::Change,1,0),(EventKind::Press,0,14),
                               (EventKind::Press,0,0)] {
        node.handlers.len=count;
        p.handlers[0].event=event;
        *p.nodes.to_mut()=vec![head,node];
        let other=BindingsRow{kind:BindingKind::Prop,id:prop,expr:words[7],..b};
        for expr in &words {
            *p.bindings.to_mut()=vec![pad,BindingsRow{expr:*expr,..b},other];
            wake_record(&p,false);
        }
    }
    node.node_type=6;
    *p.nodes.to_mut()=vec![head,node];
    for id in [165,166,167] {
        for kind in [BindingKind::Prop,BindingKind::Style] {
            *p.bindings.to_mut()=vec![pad,pad,BindingsRow{kind,id,expr:words[2],..b}];
            wake_record(&p,false);
        }
    }
    // Shift the binding table past a field and exercise the last node.
    let typed=contract::compile(include_str!("at_segments.contract")).unwrap();
    p.fields.push(typed.fields[0].clone());
    *p.bindings.to_mut()=vec![pad,pad,BindingsRow{expr:words[2],..b}];
    wake_record(&p,false);
    *p.nodes.to_mut()=vec![head;128];
    p.handlers.clear();
    wake_record(&p,false);
}

// Record the admitted plan projection separately from the byte path.
// Development admission can provide plans the shipping reader refuses.
fn typed_case(p:&Plan,opened:Option<&exact_plan::collection::CollectionPlan>) {
    let t=views::bytecode::Tables::new(p);
    let (counts, columns)=views::code_columns(p);
    let pairs=&t.p[t.p[26] as usize..t.p[27] as usize];
    println!("{}",json!({"unit_counts":counts,"unit_columns":columns,"unit_answer":pairs}));
    let headers:Vec<_>=p.fetches.iter().flat_map(|r|[r.headers.start,r.headers.len]).collect();
    let parts:Vec<_>=p.fetch_parts.iter().flat_map(|r|[r.name.0,r.value.0]).collect();
    let sites:Vec<_>=opened.into_iter().flat_map(|o|o.declaration().sites.iter())
        .flat_map(|s|[s.argument.offset,s.argument.len]).collect();
    let collection=opened.map(|opened|{
    let plan=opened.plan();
    let d=opened.declaration();
    let r=d.served.as_ref();
    let operations:Vec<_>=d.sites.iter().map(|site|site.operation as u8).collect();
    let columns=[d.key.0,d.authority as u32,u32::from(r.is_some()),r.map_or(0,|s|s.source.0),
                 r.and_then(|s|s.second_key).map_or(u32::MAX,|v|v.0),
                 r.map_or(0,|s|s.field_pointers.len() as u32),u32::from(opened.paging().is_some())];
    let flags=[d.has_mapped_fields(),d.has_composite_key(),d.is_in_served_order(),d.has_projected_order(),
               opened.paging().is_some(),exact_engine_origin::notebook_write_stamps(opened),r.is_some()];
    let facts:u32=flags.into_iter().enumerate().map(|(j,b)|u32::from(b)<<j).sum();
    json!({"columns":columns,"application":hex(plan.app_id.as_bytes()),"name":hex(d.name.as_bytes()),
           "order":hex(&d.order),"operations":hex(&operations),"facts":facts})
    });
    let l=views::links(p,|_|{});
    let v=views::project(p);
    println!("{}",json!({"typed_answer":link_words(typed_links(p,opened)),
        "nodes":hex(&v.nodes),"bindings":hex(&v.bindings),"spans":hex(&v.spans),"text":hex(&v.text),
        "meta":l.meta,"sources":l.sources,"resources":l.resources,"slots":l.slots,"derives":v.derives,
        "collection":collection,"typed_rows":t.p,"names":hex(&t.text),"code":hex(&p.code),
        "headers":headers,"parts":parts,"sites":sites,"account":classify_account(p),
        "clocks":opened.map(clock_entries)}));
}
