fn lookup(trials:u32){
    let mut seed=0x8317c15u32;
    let mut checked=0;
    for i in 0..trials {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let key=format!("x{seed}🪐");
        let mode=i%3;
        let word=if i<90 {"x"} else {key.as_str()};
        let other=if seed&8==0 {"other"} else {word};
        let component=if seed&16==0 {Some("C")} else {None};
        let owner=if seed&32==0 {Some("O")} else {None};
        let kinds=["prop","state","id","local","parameter","testId","provide","field"];
        let k=kinds[(i as usize/3)%kinds.len()];
        let request:&[&'static str]=match (i/24)%4 {
            0=>&[k], 1=>&["state","prop"], 2=>&[], _=>&[k,k]
        };
        let mut g=Graph::default();
        if i!=0 {
            g.define(k,word,Span::default(),component,owner);
            g.define("id",other,Span::default(),None,None);
            if seed&1==0 {g.define(k,word,Span::default(),component,owner);}
            if seed&2==0 {g.define("prop",word,Span::default(),None,owner);}
            if seed&4==0 {g.define("state",other,Span::default(),component,None);}
        }
        let rows=g.definitions.iter().map(|d|(d.name.as_str(),d.kind,d.component.as_deref(),d.owner.as_deref()));
        let packet=lookup_packet(mode,word,component,owner,request,rows).finish();
        let answer=match mode {
            0=>g.unique(request,word,component,owner).map(|v|v.to_string()).unwrap_or_default(),
            1=>{
                g.id(word,Span::at(1,1,2,0));
                g.references.iter().map(|r|r.to.to_string()).collect::<Vec<_>>().join(",")
            },
            _=>g.definitions.iter().rposition(|d|d.name==word).map(|v|v.to_string()).unwrap_or_default()
        };
        compare(cli_k::cli_symbol_lookup,&packet,answer.as_bytes());
        if i<120 {println!("{}",serde_json::json!(["symbol_lookup",packet,answer]));}
        checked+=1;
    }
    eprintln!("symbol_lookup {checked}");
}
