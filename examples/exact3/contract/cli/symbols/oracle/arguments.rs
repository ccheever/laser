// The reference body above is the CLI option parser up to the first
// filesystem operation. Keep help and usage distinct from query inputs.
fn argv_packet(args:&[String])->Vec<u8> {
    let mut p=Pack::default();
    p.count(args.len());
    for s in args {p.string(s)}
    p.finish()
}

fn arguments(trials:u32) {
    let index:serde_json::Value=serde_json::from_slice(include_bytes!("case-index.json")).unwrap();
    let mut fixed=vec![
        vec!["--stdin","a","--editor","--name","--stdin"],
        vec!["--stdin","--stdin","a"],vec!["--editor","--editor","a"],
        vec!["--help","--editor","--editor"],vec!["--name","--editor"],
        vec!["--stdin","--editor","a"],vec![""],vec!["a","--name",""],
        vec!["a","--name","--name","--stdin"],vec!["-"],vec!["--editor","-h"],
        vec!["a","--wrong","x"],vec!["file","--name","--editor"],
        vec!["--editor","--stdin","--name"],vec!["--stdin","-h"],vec!["--stdin"],
        vec!["file","x","--name"],vec!["file","--editor"],vec!["file","--stdin"],
    ].into_iter().map(|a|a.into_iter().map(str::to_string).collect::<Vec<_>>()).collect::<Vec<_>>();
    for row in index.as_object().unwrap().values(){
        for args in row["argv"].as_array().unwrap(){
            fixed.push(serde_json::from_value(args.clone()).unwrap());
        }
    }
    for args in fixed {
        let expected=verdict(&args);
        let p=argv_packet(&args);
        println!("{}",serde_json::json!(["symbol_arguments",p,expected]));
    }
    let words=["--stdin","--editor","--name","--help","-h","","x","--","🪐","--order","one\nline","--name="];
    let mut seed=93u32;
    let mut passed=0;
    for _ in 0..trials {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut args=Vec::new();
        for _ in 0..(seed>>16)%10 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let arg=if seed & 15 == 1 {format!("path-{seed}")}else{words[((seed>>16) as usize)%words.len()].into()};
            args.push(arg)
        }
        compare(cli_k::cli_symbol_arguments,&argv_packet(&args),verdict(&args).as_bytes());
        passed+=1;
    }
    eprintln!("symbol_arguments {passed}");
}
