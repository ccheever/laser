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
