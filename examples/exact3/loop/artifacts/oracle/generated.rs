use super::*;
use art_abi::*;
use std::io::Write;

fn selection(doc:&str, cargo:&Cargo)->Result<u64,String>{
    let metadata:serde_json::Value=serde_json::from_str(doc).map_err(|e|e.to_string())?;
    if !metadata["packages"].is_array(){return Ok(3)}
    let named:Vec<&str>=vec![];
    let excluded:Vec<&str>=vec![];
// SELECT
    if packages.is_empty(){return Ok(0)}
// DOCS
    Ok(if has_doctests {2} else {1})
}

fn frame(dst:&mut Vec<u8>,s:&str) {
    dst.extend_from_slice(&(s.len() as u32).to_le_bytes());
    dst.extend_from_slice(s.as_bytes());
}

fn products(doc:&str,log:&str,cargo:&Cargo)->Result<(usize,usize,Vec<u8>),String> {
    let toolchain=String::new();
    let metadata:serde_json::Value=serde_json::from_str(doc).unwrap();
    let output=Output{log:log.to_string(),..Default::default()};
    let mut bytes=vec![];
    let mut runs=0;
// PRODUCT
// HEADER
        frame(&mut bytes,exe);
        frame(&mut bytes,cwd.to_str().unwrap());
        frame(&mut bytes,&header);
        env.remove("RUSTUP_TOOLCHAIN");
        for (k,v) in env {frame(&mut bytes,&k);frame(&mut bytes,&v)}
        frame(&mut bytes,"");
        runs+=1;
    }
    if runs==0 && cargo.run && !cargo.build_only{return Err("no runs".into())}
    for (k,v) in &binaries {frame(&mut bytes,k);frame(&mut bytes,v)}
    frame(&mut bytes,&serde_json::to_string(&binaries).unwrap());
    Ok((runs,binaries.len(),bytes))
}

// K emits variables in declaration order. Rust's Env orders them by key.
// Compare the effective environment and reject duplicate keys.
fn canonical(raw:&[u8],runs:usize)->Vec<u8>{
    let mut src=raw;
    let mut next=||{
        let n=u32::from_le_bytes(src[..4].try_into().unwrap()) as usize;
        let s=std::str::from_utf8(&src[4..4+n]).unwrap();
        src=&src[4+n..];s
    };
    let mut out=vec![];
    for _ in 0..runs {
        for _ in 0..3 {frame(&mut out,next())}
        let mut env=BTreeMap::new();
        loop {
            let k=next();
            if k.is_empty(){break}
            assert!(env.insert(k,next()).is_none());
        }
        for (k,v) in env { frame(&mut out,k);frame(&mut out,v) }
        frame(&mut out,"");
    }
    out.extend_from_slice(src);
    out
}

fn cargo_input(line:&str,data:&mut [u8],rows:&mut [u64],buf:&mut [u8]){
    let parsed=parse(line);
    let got=lo_artifacts_parse(line.as_bytes(),data,rows).unwrap();
    assert_eq!(got,parsed.is_some() as u32,"parse {line:?}");
    let ws=parsed.as_ref().and_then(|c|c.manifest.as_ref()).map(|_|Path::new("side"));
    if let Some(c)=&parsed{
        let word=|t:u64|std::str::from_utf8(&data[(t>>32) as usize..][..t as u32 as usize]).unwrap();
        assert_eq!(&rows[..3],&[c.words.len() as u64,c.args.len() as u64,c.env.len() as u64],"{line:?}");
        assert_eq!((rows[3]!=u64::MAX).then(||word(rows[3])),c.manifest.as_deref(),"{line:?}");
        assert_eq!(&rows[4..9],&[c.build_only,c.run,c.workspace_test(),has_target_selector(&c.words),c.words.iter().any(|s|s=="--doc")].map(u64::from),"{line:?}");
        for (j,s) in c.env.iter().flat_map(|(k,v)|[k,v]).chain(&c.words).chain(&c.args).enumerate(){
            assert_eq!(word(rows[9+j]),s,"{line:?}");
        }
    }
    let expected=Plan::key(line,ws);
    let n=lo_artifacts_key(line.as_bytes(),if ws.is_some(){b"side"}else{b""},ws.is_some(),data,rows,buf).unwrap();
    assert_eq!((n!=0).then(||std::str::from_utf8(&buf[..n as usize]).unwrap()),expected.as_deref(),"key {line:?}");
    let answer=lo_artifacts_plan(line.as_bytes(),ws.is_some(),true,false,data,rows,buf).unwrap();
    let Some(cargo)=parsed else {assert_eq!(answer,1<<32);return};
    if ws.is_some() && !cargo.workspace_test(){assert_eq!(answer,2<<32);return}
    let mut command=Command::new("cargo");
// ARGV
    let mut expected=vec![];
    for arg in command.get_args(){frame(&mut expected,arg.to_str().unwrap())}
    assert_eq!(&buf[..answer as u32 as usize],expected,"argv {line:?}");
}

fn shell(line:&str,log:&str,data:&mut [u8],rows:&mut [u64],buf:&mut [u8]){
    let want=steps(line);
    let size=lo_artifacts_steps(line.as_bytes(),data,rows).unwrap();
    assert_eq!(size!=u64::MAX,want.is_some(),"steps {line:?}");
    if let Some(want)=want {
        let mut view=rows[..(size>>32) as usize].iter().copied();
        let word=|t:u64|std::str::from_utf8(&data[(t>>32) as usize..][..t as u32 as usize]).unwrap();
        for step in want{
            let t=view.next().unwrap();
            assert_eq!((t!=u64::MAX).then(||word(t)),step.joined.as_deref(),"{line:?}");
            assert_eq!(view.next(),Some(step.assignments.len() as u64));
            assert_eq!(view.next(),Some(step.words.len() as u64));
            for s in step.assignments.iter().chain(&step.words){assert_eq!(word(view.next().unwrap()),s,"{line:?}")}
        }
        assert!(view.next().is_none());
    }
    let mut ends=[0;128];
    let count=lo_artifacts_chain(line.as_bytes(),data,rows,buf,&mut ends).unwrap();
    let expected=chained_bun_steps(line).unwrap_or_default();
    assert_eq!(count as usize,expected.len(),"chain {line:?}");
    let mut i=0;
    for (k,w) in expected.iter().enumerate(){let j=ends[k] as usize;assert_eq!(&buf[i..j],w.as_bytes(),"{line:?}");i=j}
    let mut output=Output{success:true,log:log.into(),..Default::default()};
    refuse_empty_tests(line,&mut output,true,&Targets::default());
    let verdict=lo_artifacts_evidence(line.as_bytes(),log.as_bytes(),true,&[],&[],data,rows).unwrap();
    assert_eq!(verdict,needs_test_evidence(line) as u32+2*output.success as u32,"verdict {line:?} {log:?}");
    let mut state=[1,0,u32::MAX as u64,0,0,0];
    let mut suffix=[0;256];
    let used=lo_artifacts_publish(line.as_bytes(),log.as_bytes(),&[],true,&mut state,&mut suffix,data,rows,&mut []).unwrap();
    assert_eq!(state[0],output.success as u64);
    assert_eq!(state[2],output.code.map_or(u32::MAX as u64,|v|v as u32 as u64));
    assert_eq!(&suffix[..used as usize],&output.log.as_bytes()[log.len()..],"{line:?}");
    assert_eq!(lo_artifacts_count(log.as_bytes(),true).unwrap(),libtest_count(log),"{log:?}");
}

#[test]
fn artifact_generated(){
    let n:usize=std::env::var("ART_N").unwrap().parse().unwrap();
    let dir=PathBuf::from(std::env::var_os("ART_DIR").unwrap());
    let mut out=std::fs::File::create(dir.join("products.jsonl")).unwrap();
    let mut calls=BTreeMap::<&str,usize>::new();
    let mut rows=[0;2048];
    let mut data=[0;8192];
    let mut text=[0;8192];
    let mut buf=[0;8192];
    let mut seed=0x761f239au32;
    let initial=seed;
    let modes=["cargo test","cargo test --workspace","cargo build","cargo run"].map(|s|parse(s).unwrap());
    std::fs::File::create(dir.join("catalog.jsonl")).unwrap();
    let mut units=(0..3).map(|_|toml::from_str("check = 'true'\ngate = false\n").unwrap()).collect::<Vec<_>>();
    paths::examples();
    let mut env_out=std::fs::File::create(dir.join("environment.jsonl")).unwrap();
    binding_answers(&dir);
    if let Some(root)=std::env::var_os("ART_INVENTORY").filter(|s|!s.is_empty()){
        paths::inventory(Path::new(&root));
    }
    let pattern=paths::compiled();
    let mut valid=0usize;
    let mut invalid=0usize;
    let mut bytes=0;
    for i in 0..n{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let j=seed as usize;
        let pick=|v:&[&'static str],shift:usize|v[(j>>shift)%v.len()];
        let flag=pick(&["--lib","--test leaf","--doc","--features=a","--manifest-path side/Cargo.toml","--manifest-path=side/Cargo.toml","--target-dir=x","--all","--no-run","--offline","--config","--package=leaf","-p leaf","--bins","--workspace",""],7);
        let verb=pick(&["test","test","run","build","clippy","test","t","test"],5);
        let prefix=pick(&["","env A=x A=y ","env Z='hi there' B=2 ","CARGO=x ","X='☃' ","_A=3 "],12);
        let tail=pick(&[""," -- --exact"," --skip"," -- -D warnings"," 'a b'"," -- --list"," && false"," '"," # c"," -- a\nb"],17);
        let line=format!("{prefix}cargo {verb} {flag} f{seed}{tail}");
        let cmd=match j%7 {
            0=>format!("sh -c 'A=abc cargo test f{seed} && bun test foo'"),
            1=>format!("env X=1 bun test a{seed} && bun test 'a b'"),
            2=>format!("cargo test --bin leaf f{seed} -- --exact"),
            3=>format!("sh -c \"sh -c 'cargo test f{seed}'\""),
            _=>line.clone()
        };
        let log=format!("running {} tests\r\ntest f{seed} ... ok\ntest result: ok. {} passed; 0 failed;\n",seed,j%4);
        let path=format!("{}{}/{}Cargo.toml{}",pick(&["","/","../","./"],2),seed,pick(&["","../","//./","a/../../","x/"],11),pick(&["","/","/.","/..","x"],23));
        let option=format!("{}{seed}",pick(&["-p","--package=","-p=","--","-x"],15));
        let cargo=&modes[(j>>9)%4];
        let kind=pick(&["lib","proc-macro","rlib","test","bin","bench","example"],2);
        let json=format!(r#"{{"workspace_members":["id"],"workspace_default_members":[{}],"packages":[{{"id":"id","name":"p{seed}","authors":["A",null,"B\n☃"],"version":"1.2.{}-pre.1","targets":[{{"doctest":{},"kind":["{}"]}}]}}]}}"#,if j&32!=0 {r#""id""#}else{""},j%10,j&64!=0,kind);
        let message=|name:&str,kind:&str,test:bool,p:&str|format!(r#"{{"reason":"compiler-artifact","target":{{"name":"{name}","kind":["{kind}"],"src_path":"/w/src/main.rs"}},"manifest_path":"/w/Cargo.toml","package_id":"id","executable":"/out/{p}","profile":{{"test":{test}}}}}"#);
        let mut events=message("a-b",kind,j&128!=0,&seed.to_string());
        match j%13{
            0=>events=events.replace("manifest_path","absent"),
            1=>events=events.replace("package_id","absent"),
            2=>events=events.replace("src_path","absent"),
            3=>events=events.replace("compiler-artifact","build-script-executed"),
            4=>events=events.replace("executable","missing"),
            5=>events.push_str(&format!("\n{}\n{}\n{}\n",message("z","bin",false,"old"),message("a","bin",false,"a"),message("z","bin",false,"new"))),
            6=>events=format!("{{\nnot JSON\n{events}\r\n"),
            _=>{}
        }
        let bad=match i%10{
            0=>format!("{}{}{}", "[".repeat(i%132),seed,"]".repeat(i%132)),
            1=>format!("{{\n\"x\":[{seed},]}}"),
            2=>format!("{{\"x\":\"{}{}\"}}",seed,char::from((i/10%32) as u8)),
            3=>format!("[{seed}e{}]",j%600),
            4=>format!("{{\"x\":\"{seed}\\uD800\"}}"),
            _=>json.clone()
        };
        let run=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{
            environment::check(seed,&mut env_out,i<48);
            catalog::check(&mut units,seed,i<90);
            paths::generated(&pattern,seed);
            cargo_input(&line,&mut data,&mut rows,&mut buf);
            shell(&cmd,&log,&mut data,&mut rows,&mut buf);
            let t=lo_artifacts_option(option.as_bytes(),b"--package",b"-p").unwrap();
            let want=option_values(&[&option],"--package","-p");
            assert_eq!((t!=u64::MAX).then(||&option[(t>>32) as usize..][..t as u32 as usize]),want.first().copied());
            let r=lo_artifacts_relative(path.as_bytes(),&mut buf).unwrap();
            assert_eq!((r!=u32::MAX).then(||&buf[..r as usize]),relative_manifest(&path).as_deref().map(|p|p.as_os_str().as_encoded_bytes()));
            let digest=workspace_directory(Path::new(&path));
            assert_eq!(lo_artifacts_directory(path.as_bytes(),&mut buf).unwrap(),64);
            assert_eq!(&buf[..64],digest.as_bytes());
            let audit=format!("build\r\n{seed}\n{}\nbuild\n",pick(&["denied","build","build\r","denied!"],9));
            let mut counts=[0;2];
            assert!(lo_artifacts_counts(audit.as_bytes(),&mut counts).unwrap());
            assert_eq!(counts,[audit.lines().filter(|l|*l=="build").count() as u64,audit.lines().filter(|l|*l=="denied").count() as u64]);
            let docs=format!("{{{seed}}}\n{log}\r\n{}",pick(&["last","{json","", "☃"],19));
            let good=j&128!=0;
            let expected_docs=if good {docs.lines().filter(|l| !l.starts_with('{')).map(|l|format!("{l}\n")).collect::<String>()}else{docs.clone()};
            let size=lo_artifacts_documentation(docs.as_bytes(),good,&mut buf).unwrap();
            assert_eq!(&buf[..size as usize],expected_docs.as_bytes());
            let name=format!("member-{seed}");
            let member=j&4096!=0;
            let mut exclude=vec![];
            if j&256!=0 {frame(&mut exclude,&name)}
            let mut named=vec![];
            if j&64!=0 {frame(&mut named,&name)}
            let selected=exclude.is_empty() && (!named.is_empty() || member);
            assert_eq!(lo_artifacts_package(name.as_bytes(),b"id",&named,&exclude,member).unwrap(),selected as u32);
            let resource=format!("{}{}",pick(&["build:android-tool-apk","cache:carrier","cache:apple-","other"],8),if j&2048==0 {String::new()}else{seed.to_string()});
            let unit=j&16!=0;
            let native=unit && (resource.starts_with("cache:apple-") || resource=="cache:carrier");
            let device=unit && resource=="build:android-tool-apk";
            let carrier=!unit && resource=="cache:carrier";
            assert_eq!(lo_artifacts_cache(resource.as_bytes(),unit).unwrap(),native as u32+2*device as u32+4*carrier as u32);
            let all=cargo.words.iter().any(|s|s=="--workspace");
            let mut input=bad.as_bytes().to_vec();
            if i%10==7 {input=vec![34,(i/10%256) as u8,34]}
            let got=lo_artifacts_metadata(&input,&[],&[],all,&mut data).unwrap();
            let expect=match std::str::from_utf8(&input){
                Ok(v)=>selection(v,cargo),
                Err(_)=>Err(serde_json::from_slice::<serde_json::Value>(&input).unwrap_err().to_string()),
            };
            let mut error=String::new();
            match expect{
                Ok(v)=>{assert_eq!(got,v);valid+=1},
                Err(e)=>{
                    let size=lo_artifacts_diagnostic(&input,got,&mut buf).unwrap() as usize;
                    assert_eq!(std::str::from_utf8(&buf[..size]).unwrap(),e);
                    invalid+=1;error=e;
                }
            }
            let malformed=format!("[{seed},\n{}",pick(&["","}","\\","not","null !","xyz","3e+","\"\\q\"","0.1,"],19));
            let diagnostic=serde_json::from_str::<serde_json::Value>(&malformed).unwrap_err().to_string();
            let fail=lo_artifacts_metadata(malformed.as_bytes(),&[],&[],all,&mut data).unwrap();
            let size=lo_artifacts_diagnostic(malformed.as_bytes(),fail,&mut buf).unwrap() as usize;
            assert_eq!(&buf[..size],diagnostic.as_bytes(),"{malformed:?}");
            let mut stats=[0;3];
            let code=lo_artifacts_products(json.as_bytes(),events.as_bytes(),cargo.run,cargo.build_only,&mut text,&mut data,&mut buf,&mut stats).unwrap();
            let expected=products(&json,&events,cargo);
            let expected_code=match expected.as_ref().err().map(String::as_str){
                None=>0,Some("artifact has no manifest_path")=>1,Some("artifact package is absent from metadata")=>2,Some("artifact has no src_path")=>3,Some("no runs")=>4,_=>unreachable!()
            };
            assert_eq!(code,expected_code);
            let mut gold=vec![];
            if let Ok((runs,bins,want))=expected{
                assert_eq!(stats,[runs as u32,bins as u32,want.len() as u32]);
                assert_eq!(canonical(&buf[..stats[2] as usize],runs),want);
                gold=want;
            }
            if i<128{
                writeln!(out,"{}",serde_json::json!([input,all,got,error,json,events,cargo.run,cargo.build_only,expected_code,stats,gold])).unwrap();
            }
            if i<256 {
                let mut b=b"cargo test ".to_vec();b.push(i as u8);
                if std::str::from_utf8(&b).is_err(){
                    assert_eq!(lo_artifacts_parse(&b,&mut data,&mut rows).unwrap(),0);
                    assert_eq!(lo_artifacts_evidence(&b,&[],true,&[],&[],&mut data,&mut rows).unwrap(),5);
                }
                bytes+=1;
            }
        }));
        if let Err(e)=run{
            eprintln!("index {i}, seed {seed}, command {line:?}, shell {cmd:?}, path {path:?}, metadata {bad:?}, products {json:?} {events:?}");
            std::panic::resume_unwind(e);
        }
        *calls.entry("metadata").or_default()+=1;
        for key in ["environment","candidates","assign","paths","publish","parse","key","plan","steps","chain","evidence","count","option","relative","metadata","products","diagnostic","counts","documentation","directory","cache","package"]{*calls.entry(key).or_default()+=1}
    }
    std::fs::write(dir.join("generated.json"),serde_json::json!({"seed":initial,"calls":calls,"valid_json":valid,"invalid_json":invalid,"tag_bytes":bytes}).to_string()).unwrap();
}
