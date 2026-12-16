// Test-only completion for the external device Cargo process. Real wrapper
// publication, argument formation, archive parsing and registry calls run.
    let row=serde_json::json!([program,args,command.get_envs()
        .find(|(key,_)| *key=="MACOSX_DEPLOYMENT_TARGET")
        .and_then(|(_,v)|v).and_then(|v|v.to_str())]);
    fs::write(std::env::var_os("ORIGIN_RECIPE").unwrap(),row.to_string()).unwrap();
    match args.iter().position(|a|a=="--target").map(|at|args[at+1].as_str()) {
        Some("missing")=>Ok("{}".into()),
        Some("error")=>Err("recipe refused".into()),
        _=>Ok(r#"{"reason":"compiler-artifact","target":{"name":"exact_apple_origin"},"filenames":["ignored.bin","selected.a"]}"#.into()),
    }
