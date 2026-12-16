#[test]
fn lo_process_vectors() {
    use serde_json::json;
    let mut rows = Vec::new();
    let script = include_str!("process_tests.rs");
    let names = script.split("#[test]").nth(1).unwrap().lines()
        .filter_map(|line| line.trim().strip_prefix('"')?.strip_suffix("\","));
    let mut seed = 3701_u32;
    for name in names.chain(["", "CARGO_TARGET_RUNNER", "CARGO_TARGET__RUNNER",
        "CARGO_TARGET__RUSTDOCFLAGS", "CARGO_TARGET__RUSTFLAGS", "CARGO_TERM_",
        "CARGO_BUILD_RUSTC", "RUSTC_", "RUSTDOC_", "CARGO_PROFILE_", "CARGO_TARGET_",
        "CARGO_BUILD_RUSTDOCFLAGS", "CARGO_TARGET_RUNNER_suffix"]) {
        for n in [name, &format!("{name}x"), &format!("x{name}"), &name[..name.len().saturating_sub(1)]] {
            rows.push(json!(["scrub", n, scrubbed(n)]));
        }
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = format!("CARGO_TARGET_{seed}_{name}");
        rows.push(json!(["scrub", n, scrubbed(&n)]));
    }
    for s in ["", "budget-exceeded", "interrupted", MACHINE_LIMIT, "machine-limit",
        "budget-exceede", "interrupte", "unknown", "xinterrupted", "xbudget-exceeded"] {
        for log in [s.to_string(), format!("{s}: try again")] {
            let converted = command_output(Err(log.clone())).is_ok_and(|o| o.timed_out
                && !o.success && o.code.is_none() && o.log == log && o.elapsed_ms == 0 && o.cpu_ms == 0);
            rows.push(json!(["reason", log, stopped(&log) as u32 + converted as u32]));
        }
    }
    for s in ["", "a", "é🙂x", "𐀀€\n", "e\u{301}x", "tail\0end"] {
        for n in 0..=s.len()+1 {
            rows.push(json!(["tail", s, n, s.len()-tail(s,n).len()]));
        }
    }
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("a.lock");
    let lease = crate::lease::Lease::acquire(&path, Duration::ZERO).unwrap();
    let holder = path.with_extension("holder.json");
    let expired=lease.check().unwrap_err();
    assert!(expired.contains("expired"));
    rows.push(json!(["failure",expired,48]));
    let invalid=crate::lease::Lease::acquire(Path::new(""),Duration::ZERO).err().unwrap();
    rows.push(json!(["failure",invalid,40]));
    for text in ["", r#"{"pid":7,"expires":40}"#, r#"{"expires":0,"pid":4294967295}"#,
        r#"{"other":[1,null],"\u0070id":1,"expires":18446744073709551615}"#,
        "[4294967295,0]", "[4294967296,0]", "[4832530565,0]",
        "[1,2]", "{}", "[1,2,3]", "{", r#"{"pid":0,"pid":1,"expires":2}"#,
        r#"{"pid":4294967296,"expires":0}"#, r#"{"pid":-1,"expires":0}"#] {
        if text.is_empty() { std::fs::remove_file(&holder).unwrap(); }
        else { std::fs::write(&holder,text).unwrap(); }
        let e=crate::lease::Lease::acquire(&path,Duration::from_secs(30)).err().unwrap();
        let msg=if e.contains("remove the corrupt cache entry") { "" } else { &e };
        rows.push(json!(["busy",text,msg]));
    }
    drop(lease);
    assert!(!holder.exists());
    let long = crate::lease::Lease::acquire(&path, Duration::MAX).unwrap();
    long.check().unwrap();
    let desc: serde_json::Value=serde_json::from_slice(&std::fs::read(holder).unwrap()).unwrap();
    rows.push(json!(["saturate","",desc["expires"]]));
    drop(long);
    for name in ["/d/.lock","/d/x.lock","/d/..b","/d/..long","/d/..b/","/d/...b","/d/..a.b",
                 "/d/a.lock/","/d/x/.","/d/..","/d/a/./.","/d//x","/d/./x","/d/foo././",
                 ".","./","..","././x","a///b.","a/./","/","/.",""] {
        let lock=Path::new(name);
        rows.push(json!(["holder_path",name,lock.parent(),lock.with_extension("holder.json")]));
    }
    // Observe the actual file chosen by Lease::acquire. Normalize only
    // the temporary directory and process id, leaving the expiry intact.
    for name in [".lock", "a.lock", ".a.lock", "b.", "...b", "plain"] {
        let dir=temp.path().join("d");
        let lock=dir.join(name);
        let long=crate::lease::Lease::acquire(&lock, Duration::from_secs(u64::MAX)).unwrap();
        let metadata=lock.with_extension("holder.json");
        let text=std::fs::read_to_string(&metadata).unwrap();
        let pid=std::process::id().to_string();
        let normalized=text.replacen(&format!(":{}",pid),":7",1);
        let desc:serde_json::Value=serde_json::from_str(&text).unwrap();
        assert_eq!(desc["pid"],std::process::id());
        let live=long.check().is_ok();
        let relative=|path:&Path|format!("/{}",path.strip_prefix(temp.path()).unwrap().display());
        rows.push(json!(["lease",relative(&lock),relative(&metadata),u64::MAX,desc["expires"],normalized,live]));
        drop(long);
        assert!(!metadata.exists());
    }
    use std::cell::Cell;
    for (script, merged, lossy, stop_at, expire_at) in [
        ("printf ok",true,true,1,0),
        ("printf ok",true,true,2,0),
        ("printf ok",true,true,3,0),
        ("printf ok",true,true,0,1),
        ("printf ok",true,true,0,2),
        ("true",true,true,0,3),
        ("printf out; printf err >&2",true,true,0,0),
        ("printf out; printf err >&2",false,false,0,0),
        ("printf out; printf err >&2; exit 7",false,false,0,0),
        ("printf '\\377x'",false,true,0,0),
        ("printf '\\377x'",false,false,0,0),
        ("false",true,true,0,0),
    ] {
        let stops=Cell::new(0);
        let expires=Cell::new(0);
        let mut observed=None;
        let out=run_observed_with_utf8(shell_command(temp.path(),script),
            ||{expires.set(expires.get()+1); expires.get()==expire_at},
            ||{stops.set(stops.get()+1); (stops.get()==stop_at).then(||"pending".to_owned())},
            merged,lossy,|b|observed=Some(b.to_vec()),||Ok(None));
        let response=match out {
            Ok(v)=>json!([v.success,v.timed_out,v.code,v.log]),
            Err(e)=>json!(e),
        };
        rows.push(json!(["run",script,merged,lossy,stop_at,expire_at,observed,response]));
    }
    for bytes in [b"a\xffx".as_slice(),b"\xe2\x82",b"\xf0\x80\x80\x80",b"\x80\xe2\x82x",b"ok", "你好".as_bytes()] {
        rows.push(json!(["lossy","",bytes,String::from_utf8_lossy(bytes)]));
    }
    for name in ["", "0", "42", "1234", "2147483647","2147483648","-1","+1","01"," 42","42 ", "42x", "é"] {
        rows.push(json!(["pid",name,name.parse::<i32>().ok().filter(|n|*n>0).unwrap_or(0)]));
    }
    // Obtain traversal, tags, alias policy and refusals from the original
    // recursive walker. Normalize just the random temporary prefix before
    // submitting the observed parts to the original digest implementation.
    let top=temp.path().canonicalize().unwrap();
    let home=top.join("h");
    std::fs::create_dir(&home).unwrap();
    std::fs::write(home.join("f"),"include='config.toml'").unwrap();
    for doc in ["","[build]\nrustflags=['x']","include='f'","include=['missing','f']",
        "[[include]]\npath='f'\noptional=true","include=7","bad=",
        "include=['f','f']","include={path='f'}","include=[]"] {
        let root=home.join("config.toml");
        std::fs::write(&root,doc).unwrap();
        let mut files=vec![];
        let mut seen=std::collections::BTreeSet::new();
        let result=configuration_file(&root,&mut seen,&mut files);
        let err=match result {
            Ok(())=>0,
            Err(msg) if msg.contains("include names a path")=>84,
            Err(msg) if msg.contains("TOML parse error")=>83,
            Err(msg)=>panic!("{msg}"),
        };
        let prefix=top.to_str().unwrap();
        let mut parts:Vec<Vec<u8>>=Vec::new();
        let mut child=false;
        for (tag,path,bytes) in files {
            let relative=path.strip_prefix(prefix).unwrap();
            if relative=="/h/f" {child=true;}
            parts.push(tag.to_vec());
            parts.push(relative.as_bytes().to_vec());
            parts.push(if tag==b"seen" {bytes.strip_prefix(prefix.as_bytes()).unwrap().to_vec()} else {bytes});
        }
        let hash=crate::tree::digest(parts.iter().map(Vec::as_slice));
        rows.push(json!(["config",doc,child,err,hash]));
    }
    for script in ["","echo witness","printf '  err  '; exit 2","printf 'é'"] {
        let command=shell_command(temp.path(),script);
        let args=std::iter::once(command.get_program()).chain(command.get_args())
            .map(|s|s.to_str().unwrap()).collect::<Vec<_>>();
        let stdout=capture(temp.path(),&args,&[],None);
        let raw=command.get_args().last().unwrap().to_str().unwrap();
        let output=shell(temp.path(),raw,Instant::now()+Duration::from_secs(60)).unwrap();
        rows.push(json!(["shell",script,args.join("\0"),output.log,output.success,stdout.unwrap_or_else(|e|e)]));
    }
    for text in ["[toolchain]\nchannel='  1.100.1  '","toolchain.channel='stable'","[toolchain]\nchannel=7","bad="] {
        let channel=toml::from_str::<toml::Value>(text);
        let result=match channel {
            Ok(t)=>t.get("toolchain").and_then(|t|t.get("channel")).and_then(|c|c.as_str())
                .map(|s|json!(s.trim())).unwrap_or(json!(-2)),
            Err(_)=>json!(-1),
        };
        rows.push(json!(["channel",text,result]));
    }
    for msg in ["io error","permission denied",""] {
        let log=process_error(std::io::Error::other(msg.to_owned()),||"open command log".into());
        rows.push(json!(["io",msg,log]));
    }
    let output = temp.path().join("fixture.json");
    for mask in [0_u32, 15, 48, 63] {
        let mut child=Command::new(std::env::current_exe().unwrap());
        child.args(["--exact","process::lo_fixture_vectors"]).env_clear().env("LO_FIXTURE",&output)
            .env("LO_MASK",mask.to_string());
        for (i,key) in ["PATH","HOME","TMPDIR","DEVELOPER_DIR","CARGO_HOME","RUSTUP_HOME"].iter().enumerate() {
            if mask & (1<<i)!=0 { child.env(key,"inherited"); }
        }
        let result=child.output().unwrap();
        assert!(result.status.success(),"{}",String::from_utf8_lossy(&result.stdout));
        let data: Vec<serde_json::Value>=serde_json::from_slice(&std::fs::read(&output).unwrap()).unwrap();
        rows.extend(data);
    }
    for doc in [b"a=".as_slice(), b"include=7", b"a=1\na=2",b"include=['x'",b"\xff",b"ab\xe2\x82",b"\xe2\x82X"] {
        let file=home.join("config.toml");
        std::fs::write(&file,doc).unwrap();
        let refusal=configuration_file(&file,&mut Default::default(),&mut vec![]).unwrap_err();
        rows.push(json!(["config_error",doc,refusal.replacen(file.to_str().unwrap(),"config.toml",1)]));
    }
    for root in ["","/","//",".","./","./x","a/.","a/./b","a/../b","/./a///b/./",".././x","././.","a///"] {
        let mut paths=String::new();
        for dir in Path::new(root).ancestors() {
            for leaf in ["config","config.toml"] {
                paths.push_str(dir.join(".cargo").join(leaf).to_str().unwrap());
                paths.push('\0');
            }
        }
        rows.push(json!(["roots",root,paths]));
    }
    let path=temp.path().join("errors.lock");
    let _guard=crate::lease::Lease::acquire(&path,Duration::MAX).unwrap();
    let holder=path.with_extension("holder.json");
    for doc in [r#"{"x":["\ud800",truX]}"#,r#"{"x":[1e400,truX]}"#,r#"{"pid":"wrong"}"#,
        r#"["",0]"#,r#"[1,"a\tb"]"#,r#"[1,"\u0061b"]"#,r#"[1,"é"]"#,
        r#"{"pid":[]}"#,r#"{"expires":{}}"#,r#"[1,false]"#,r#"[true,0]"#,
        "null","true","12",r#""bad""#,r#"{"x":["\ud800",falX]}"#,
        "[1,2","[1,2,]","[1,2,33]",r#"{"pid":1,"pid" :2}"#,
        "{\"pid\":1,\"expires\":2,\"expires\"\n:3}",
        r#"{"x":-"#,r#"{"x":1e"#,r#"{"x":1."#,r#"{"x":[1,]}"#,r#"{"x":{"a":1,}}"#,
        r#"{"x":["\udc00\ud"#,r#"{"x":"\udc00\ud80g","pid":1}"#,
        "[1,2,","[1,2 \n ","[1,2,  \n 333]","[1,2 3]","[1,2,{}]",
        r#"{"pid":1,"pid"  }"#, r#"{"x":1e+"#, r#"{"x":-}"#,
        r#"{"x":["\ud800\udgge"]}"#, r#"{"x":["\udc00\q"]}"#,
        r#"{"x":[1-400]}"#, r#"{"x":{"a":1-4}}"#, r#"{"x":[1-"#, r#"{"x":[01]}"#, r#"{"x":[-0-1],"pid":1}"#, r#"{"x":[1.5-2]}"#,
        r#"{"x":"abc"#, r#"{"x":["\u0041bc"#, r#"{"x":[1e400,[],null,{"a":"b\n"}"#, r#"{"x":[{"a":[1,{"b":null}]},"pid""#, r#"{"x":[{}1]}"#, r#"{"x":{"a":[1,{"b":null}],"#, r#"{"x":{"a":1,"#, r#"{"x":{"a":[1,{"b":n"#, r#"{"pid":12,"expires":3}5}"#, r#"{"pid":12,"expires":34}}"#, r#"{"pid":1}"#, r#"{"pid":1},"expires":345}"#] {
        std::fs::write(&holder,doc).unwrap();
        let e=crate::lease::Lease::acquire(&path,Duration::ZERO).err().unwrap();
        rows.push(json!(["holder_error",doc,e.strip_prefix(&format!("{}: ",holder.display())).unwrap()]));
    }
    for name in ["1+", "++1", "1+2", "+12", "1++", "+", "+0", "0+1"] {
        rows.push(json!(["pid",name,name.parse::<i32>().ok().filter(|n|*n>0).unwrap_or(0)]));
    }
    for name in ["/d/.a", "/d/.a/", "/d/.."] {
        let lock=Path::new(name);
        rows.push(json!(["holder_path",name,lock.parent(),lock.with_extension("holder.json")]));
    }
    std::fs::write(std::env::var("LO_VECTORS").unwrap(),
        serde_json::to_string_pretty(&rows).unwrap()).unwrap();
}

#[test]
fn lo_fixture_vectors() {
    let path=std::path::PathBuf::from(std::env::var_os("LO_FIXTURE").unwrap());
    let mask:u32=std::env::var("LO_MASK").unwrap().parse().unwrap();
    let mut rows=vec![];
    let root=path.parent().unwrap().join(format!("fixture-{mask}"));
    let cargo=crate::test_environment::cargo_home(&root);
    for mode in 0..3 {
        if mode==1 { std::fs::create_dir_all(&cargo).unwrap(); }
        if mode==2 { std::fs::create_dir_all(cargo.join("rustup")).unwrap(); }
        for size in [0,8,64] {
            let mut cmd=Command::new("true");
            if mode!=0 {cmd.current_dir(root.join("leaf"));}
            for i in 0..size {cmd.env(format!("FIXTURE_{i}"),"declared");}
            let count=crate::test_environment::prepare(&mut cmd);
            let mut ids=vec![];
            for (k,v) in cmd.get_envs() {
                if k.to_str().unwrap().starts_with("FIXTURE_"){continue}
                let value=v.unwrap();
                let h=value=="inherited";
                let id=match k.to_str().unwrap() {
                    "PATH"=>1,"HOME"=>2,"TMPDIR"=>3,"DEVELOPER_DIR"=>4,
                    "CARGO_HOME" if h=>5,"RUSTUP_HOME" if h=>6,
                    "CARGO_HOME"=>7,"CARGO_NET_OFFLINE"=>8,"RUSTUP_HOME"=>9,
                    "CARGO_INCREMENTAL"=>10,"CARGO_BUILD_JOBS"=>11,
                    "CARGO_CACHE_AUTO_CLEAN_FREQUENCY"=>12,"RUSTUP_AUTO_INSTALL"=>13,
                    "RUSTUP_TOOLCHAIN"=>14,_=>unreachable!(),
                };
                ids.push(id);
            }
            let bits=ids.iter().fold(0u32,|m,i|m|(1<<i));
            rows.push(serde_json::json!(["fixture","",mask,mode,size,count,bits]));
        }
    }
    std::fs::write(path,serde_json::to_vec(&rows).unwrap()).unwrap();
}
