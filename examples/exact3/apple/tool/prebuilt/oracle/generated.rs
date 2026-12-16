fn rnd(state:&mut u64)->u64 {
    *state^=*state<<13;
    *state^=*state>>7;
    *state^=*state<<17;
    *state
}

fn graph(i:u64,v:u64) {
    let workspace=Path::new("/w");
    let mut names=&["a","a"][..];
    let mut path=format!("/w/a/{v}/Cargo.toml");
    let mut edges=r#"[{"pkg":"b","dep_kinds":[{"kind":"dev"},{"kind":null}]},{"pkg":"c","dep_kinds":[{}]}]"#;
    let mut b=r#"{"id":"b","source":"registry"}"#;
    let mut members=r#"["a","b","a"]"#;
    match i%25 {
        0=>names=&[],1=>names=&["missing"],2=>members="[0]",3=>path="/w".into(),
        4=>path="/w2/m".into(),5=>edges="[{}]",6=>edges=r#"[{"dep_kinds":[{}]}]"#,
        7=>edges=r#"[{"dep_kinds":[{"kind":"dev"}]}]"#,8=>edges="null",
        9=>b="null",10=>b=r#"{"id":"b"}"#,11=>path="/w/./a//z/./Cargo.toml".into(),
        12=>path="/w/a-b/Cargo.toml".into(),13=>path="/w/Cargo.toml".into(),
        14=>path="/w/a/z/Cargo.toml".into(),15=>members="null",16=>edges=r#"[{"dep_kinds":[]}]"#,
        17=>path="/w/☂/a".into(),18=>path="/w/../foo".into(),
        19=>names=&["c","a"],20=>names=&["a","c"],_=>()
    }
    let mut raw=format!(r#"{{"x":{v},"packages":[{{"name":"a","id":"a","source":null,"manifest_path":"{path}"}},{b},{{"id":"c","name":"c","manifest_path":"/w/a/z/Cargo.toml"}}],"workspace_members":{members},"resolve":{{"nodes":[{{"id":"a","deps":{edges}}},{{"id":"b","deps":[{{"pkg":"a","dep_kinds":[{{}}]}}]}},{{"id":"c","deps":[]}}]}}}}"#);
    if i%7==0 {
        let p=v as usize%raw.len();
        if raw.is_char_boundary(p) {raw.truncate(p)}
    } else if i%7==1 {
        for key in ["packages","workspace_members","nodes","id","deps","pkg","dep_kinds","manifest_path"] {
            if rnd(&mut (v^(key.len() as u64)))%4==0 {raw=raw.replacen(key,"?",1)}
        }
    }
    let want=reference(&raw,workspace,names);
    if i<55 {
        let (tag,data)=match &want{
            Err(e)=>(1,e.as_bytes().to_vec()),
            Ok((roots,hash))=>{
                let mut data=(roots.len() as u64).to_le_bytes().to_vec();
                for r in roots {data.extend((r.len() as u64).to_le_bytes());data.extend(r.as_bytes())}
                data.extend(hash);
                (0,data)
            }
        };
        vector("metadata",i,serde_json::json!([raw,names,tag,data]));
    }
    let got=k_graph(&raw,workspace,names);
    assert_eq!(got,want,"seed 17 case {i} {names:?} {raw:?}");
}

fn main(){
    let n=std::env::args().nth(1).unwrap().parse::<u64>().unwrap();
    let which=std::env::args().nth(2).unwrap();
    let mut state=17;
    if which=="pack" || which=="all" {
        let mut invalid=0;
        let mut count=0;
        while invalid<n {
            invalid+=generated_pack(count,rnd(&mut state)) as u64;
            count+=1;
        }
        println!("commit_error {invalid}");
        for name in ["commit","xcode","observation","ledger"] {println!("{name} {count}")}
    }
    let mut state=17;
    if which=="holder" || which=="all" {
        for i in 0..n {let v=rnd(&mut state); holder(i,v); inspection::run(i,v)}
        println!("holder {n}\ndecode_holder {n}\nrunning {n}");
    }
    let mut state=17;
    if which=="inputs" || which=="all" {
        for i in 0..n {selections(i,rnd(&mut state))}
        for test in ["env","environment","swift","file","files"] {println!("{test} {n}")}
    }
    let mut state=17;
    if which=="graph" || which=="all" {
        for i in 0..n {graph(i,rnd(&mut state))}
        println!("metadata {n}");
    }
}

fn selections(i:u64,v:u64) {
    use std::os::unix::ffi::OsStringExt;
    let keys=["RUSTC","CARGO_TARGET_DIR","CARGO_BUILD_JOBS","CARGO_BUILD_TARGET_DIR",
        "CARGO_HOME","HOME","SDKROOT","RUSTFLAGS","ICU4X_DATA_DIR","CARGO_FEATURE_","CC_",
        "DEVELOPER_DIR","DYLD_","CARGO_PROFILE_","RUSTC_","CARGO_CFG_","CXX","CXXFLAGS","CFLAGS","AR_","LDFLAGS"];
    let mut key=keys[i as usize%keys.len()].as_bytes().to_vec();
    if i%2==0 {key.extend(v.to_le_bytes())} else {key.extend(v.to_string().bytes())}
    let key=std::ffi::OsString::from_vec(key);
    let raw=key.as_encoded_bytes();
    assert_eq!(k::at_prebuilt_env(raw).unwrap(),prebuilt_build_environment(&key),"{i} {raw:?}");
    let env:EnvRows=vec![("CARGO_HOME".into(),"".into()),(key.clone(),"".into()),("RUSTC".into(),"".into()),
        ("HOME".into(),"".into()),(key,"".into()),(keys[(v%keys.len() as u64) as usize].into(),"".into())];
    let map=env.iter().enumerate().map(|(i,(k,_))|(k.as_os_str(),i as u32)).collect::<BTreeMap<_,_>>();
    let mut expected=vec![];
    for s in ["CARGO_HOME","HOME"] {expected.push(map.get(std::ffi::OsStr::new(s)).copied().unwrap_or(u32::MAX))}
    expected.extend(map.iter().filter(|(key,_)|prebuilt_build_environment(key)).map(|(_,v)|*v));
    if i<32 {
        let keys=env.iter().map(|(k,_)|k.as_encoded_bytes()).collect::<Vec<_>>();
        vector("environment",i,serde_json::json!([keys,expected]));
    }
    assert_eq!(k_env(&env),expected,"env {i} {env:?}");
    let words=["-framework","-Xcc","-D","","-F","A B","☂","-D\0","-D\n"];
    let args=vec![words[i as usize%words.len()].to_owned(),words[(v%words.len() as u64) as usize].to_owned(),v.to_string()];
    let mut raw=vec![];
    let ends=args.iter().map(|s|{raw.extend_from_slice(s.as_bytes());raw.len() as u32}).collect::<Vec<_>>();
    let mut buf=[0;192];
    let n=k::at_prebuilt_swift(&raw,&ends,&mut buf).unwrap();
    assert_eq!(&buf[..n as usize],swift_flag_selection(&args).as_bytes(),"{i} {args:?}");
    let dirs=["benches","tests","target","./","apple/tool/tests/accessibility","a/..","t","//","x"];
    let ext=[".rs",".md","_tests.rs","/.","☂",""];
    let path=format!("{}/{v}{}",dirs[i as usize%dirs.len()],ext[v as usize%ext.len()]);
    let files=format!("{path}\0a\0{path}\0x\0\0");
    let mut hash=Sha256::new();
    reference_files::hash_files(&mut hash,Path::new(""),&files,|_| Ok(vec![])).unwrap();
    let mut spans=[0;12];
    let n=k::at_prebuilt_files(files.as_bytes(),&mut spans).unwrap();
    let mut actual=vec![];
    for &x in &spans[..n as usize] {
        let len=x>>32;
        actual.extend(len.to_le_bytes());
        actual.extend(&files.as_bytes()[x as u32 as usize..][..len as usize]);
        actual.extend(0u64.to_le_bytes());
    }
    assert_eq!(actual,hash.0,"{i} {files:?}");
    let mut single=Sha256::new();
    reference_files::hash_files(&mut single,Path::new(""),&path,|_|Ok(vec![])).unwrap();
    assert_eq!(k::at_prebuilt_file(path.as_bytes()).unwrap(),!single.0.is_empty(),"{i} {path:?}");
}
fn vector(name:&str,i:u64,value:serde_json::Value){
    use std::io::Write;
    let mut f=std::fs::OpenOptions::new().create(true).write(true).truncate(i==0).append(i!=0).open(format!("{name}.jsonl")).unwrap();
    writeln!(f,"{value}").unwrap();
}
