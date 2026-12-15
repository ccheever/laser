fn registry_record(selected:&[&str], accessible:bool, kind:u32, clock:u8, account:bool, borders:bool) {
    let registry = if kind==0 { Registry::Ordinary } else {
        let collection = [OriginCollection::Flat, OriginCollection::Projected,
                          OriginCollection::Notebook][kind as usize-1];
        Registry::Origin { collection, clock, account }
    };
    let result = emit_registry(selected, accessible, registry, borders);
    let (header, swift, error) = match result {
        Ok((header,swift)) => (header,swift,String::new()),
        Err(err) => (String::new(),String::new(),err.to_string())
    };
    println!("{}", json!({"registry_case":selected, "accessible":accessible,
        "kind":kind,"clock":clock,"account":account,"borders":borders,
        "header":header,"swift":swift,"error":error}));
}

fn registry_cases() {
    include!("at_registry_cases.in");
    for name in NAMES { registry_record(&[name], true, 0, 0, false, false); }
    for kind in 0..=3 {
        for account in [false,true] {
            for clock in [0,1,9,10,99,100,255] {
                registry_record(NAMES, clock%2==0, kind, clock, account, kind==0 && account);
            }
        }
        for list in [
            &["transport","requests","requests_account"][..],
            &["lists","requests","list_seek","lists","router","requests"],
            &["list_seek","geometry","settings","components"],
            &["list_seek","requests_account","transport"],
            &["router","lists","row_pairs","unknown"],
            &["lists","", "list_seek"], &["λ/🔑"], &["list\0seek"], &["Lists"], &["list_seeker"],
        ] {
            registry_record(list, true, kind, 4, false, false);
        }
        registry_record(&[], false, kind, 6, true, true);
    }
}

fn grid_case(p:&Plan) {
    let v=views::project(p);
    for origin in [false,true] {
        for router in [false,true] {
            let config = if origin { Registry::Origin {
                collection: OriginCollection::Flat,clock:7,account:false } } else { Registry::Ordinary };
            let required=RequiredLinks {router:router.then_some(()),..RequiredLinks::default()};
            let ((header,swift),present)=registry(p,&required,config).unwrap();
            let names = if router {vec!["router"]} else {vec![]};
            println!("{}",json!({"registry_case":names,"grid":hex(&v.bindings),
                "router":router,"present":present,"kind":u32::from(origin),"clock":7,
                "account":false,"accessible":selection::accessibility(p),
                "borders":header.contains("exact_links_border_grid("),
                "header":header,"swift":swift,"error":""}));
        }
    }
}

fn grid_cases(bound:&Plan) {
    let (mut c,mut swift)=(String::from("h"),String::from("s"));
    link_border_grid(&mut c,&mut swift);
    println!("{}",json!({"grid_fragment":true,"header":&c[1..],"swift":&swift[1..],"error":""}));
    include!("at_borders.in");
    let mut p=bound.clone();
    let mut b=p.bindings.get(0).unwrap();
    p.bindings.to_mut().clear();
    grid_case(&p);
    for kind in [BindingKind::Style,BindingKind::Prop] {
        for id in [42,43,44,45,46,47] {
            b.kind=kind;
            b.id=id;
            *p.bindings.to_mut()=vec![b];
            grid_case(&p);
        }
    }
    *p.bindings.to_mut()=vec![b;11];
    grid_case(&p);
    p.bindings.to_mut()[10].id=43;
    p.bindings.to_mut()[10].kind=BindingKind::Style;
    grid_case(&p);
}
