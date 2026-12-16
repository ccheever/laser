
fn observe(dir:&Path,tag:&str,state:&str) {
    let files=["app.contract","app.forma","node_modules/@acme/reading/package.json",
               "node_modules/@acme/reading/index.contract","node_modules/@acme/reading/reading.forma"];
    let mut inputs=Vec::new();
    for path in files {
        let bytes=std::fs::read(dir.join(path)).unwrap();
        let expected=digest(&bytes);
        let mut actual=[0;64];
        assert_eq!(fw::cli_digest_of(&bytes,&mut actual).unwrap(),64);
        assert_eq!(actual.as_slice(),expected.as_bytes());
        inputs.push(expected);
    }
    let app=std::fs::read_to_string(dir.join(files[1])).unwrap();
    let lib=std::fs::read_to_string(dir.join(files[4])).unwrap();
    let texts=[app.as_str(),lib.as_str()];
    let expected=original::retention_key(&texts);
    let actual=port::retention_key(&texts);
    assert_eq!(actual,expected,"{tag} {state}");
    println!("WATCH_INPUT {}",serde_json::json!({
        "case":tag,"state":state,"inputs":inputs,"key":digest(expected.as_bytes()),"length":expected.len()
    }));
}
