// Compiled only beside the pinned lease::Holder, never in the adapter.
#[test]
fn lo_generated_holder() {
    use crate::lo_generated_k::ffi as k;
    use std::os::unix::ffi::OsStrExt;
    let mut paths=0;
    let mut no_parent=0;
    let mut seed=0x632b093du32;
    let mut accepted=0;
    let mut refused=0;
    let mut differing=0;
    let mut first=None;
    let mut classes=std::collections::BTreeMap::new();
    let mut stack=Vec::new();
    let mut buf=[0;4096];
    let mut rendered=[0;4320];
    let mut messages=0usize;
    for i in 0..1_000_000u32 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        // Drive op 4 up to its first OS request. Compare the byte loans
        // directly, without ever opening a generated path on the host.
        let prefix=["/d/","./","a//b/./","../","/","d///","","././"][(i/16%8) as usize];
        let tail=match i%16 {
            0=>format!(".{seed}"),1=>format!("..{seed}"),2=>format!("...{seed}"),
            3=>format!("..{seed}.lock"),4=>format!("{seed}."),5=>format!(".{seed}.x"),
            6=>format!("..{seed}/"),7=>format!("a{seed}/./"),8=>format!("{seed}/../.x"),
            9=>format!("{seed}///file.lock"),10=>format!("{seed}/./.."),11=>".".into(),
            12=>"..".into(),13=>String::new(),14=>format!("..{seed}/./"),_=>format!("{seed}.lock")
        };
        let mut input=vec![0;24];
        input.extend(prefix.as_bytes());
        if i%16==15 {input.push((i/128) as u8);}
        input.extend(tail.as_bytes());
        let path=Path::new(std::ffi::OsStr::from_bytes(&input[24..]));
        let mut state=[0;48];
        let mut slab=[0;512];
        let op=k::lo_process_step(0,4,&input,&mut state,&mut slab,&[]).unwrap();
        if let Some(parent)=path.parent() {
            assert_eq!(op,18,"path case {i} {path:?}");
            assert_eq!(&input[state[7] as usize..][..state[8] as usize],parent.as_os_str().as_bytes(),"parent case {i} {path:?}");
            assert_eq!(&slab[192..][..state[27] as usize],path.with_extension("holder.json").as_os_str().as_bytes(),"holder case {i} {path:?}");
        } else {
            no_parent+=1;
            assert_eq!((op,state[15]),(0,40),"path case {i} {path:?}");
        }
        paths+=1;
        let holder_path=path.with_extension("holder.json");
        let want=format!("{}: denied",holder_path.display());
        let len=k::lo_process_lease_failure(55,holder_path.as_os_str().as_bytes(),b"denied",&mut rendered).unwrap();
        assert_eq!(want.as_bytes(),&rendered[..len as usize],"lease path {i} {path:?}");
        messages+=1;
        let pid=seed;
        let expiry=(u64::from(seed)<<32)|u64::from(i);
        let choice=i%48;
        let ws=[""," ","\n","\t\r\n  "][(i/48%4) as usize];
        let mut doc=match choice {
            0=>format!(r#"{{"pid":{pid},"expires":{expiry}}}"#),
            1=>format!(r#"{{"expires":{expiry},"\u0070id":{pid}}}"#),
            2=>format!("[{pid},\n {expiry}]"),
            3=>format!(r#"{{"expires":{expiry}}}"#),
            4=>format!(r#"{{"pid":{pid}}}"#),
            5=>format!(r#"{{"pid":{pid},"pid":0,"expires":{expiry}}}"#),
            6=>format!(r#"{{"expires":{expiry},"expires":0}}"#),
            7=>format!("[{},0]",u64::from(pid)+4294967296),
            8=>format!("[{pid},18446744073709551615] "),
            9=>format!(r#"{{"extra":{{"x":[1e400,[],null]}},"pid":{pid},"expires":{expiry}}}"#),
            10=>format!("[{pid},"),
            11=>format!("[{pid},{expiry}]false"),
            12=>format!("[{pid}]"),
            13=>format!("{{\n\"pid\":{pid},\n\"expires\":{expiry},}}"),
            14=>format!(r#"{{"pid":{pid},"expires":{expiry},"a very long extra key":"\ud800"}}"#),
            15=>format!("[{pid},0,1]"),
            16=>format!(r#"{{"pid":{pid},"expires":{expiry},"x":"?"}}"#),
            17=>format!(r#"{{"?":0,"pid":{pid},"expires":{expiry}}}"#),
            18=>format!(r#"{{"pid":{pid},"expires":{expiry} "#),
            19=>format!(r#"{{"pid":{pid},"expires":-1}}"#),
            20=>format!(r#"{{"pid":{pid},"expires":18446744073709551616}}"#),
            21=>format!("[{pid},null]"),
            22=>format!(r#"{{"pid":{pid},"expires":{expiry},"x":false}}"#),
            24=>format!(r#"{{"x":["\ud800",truX],"pid":{pid}}}"#),
            25=>format!(r#"{{"x":[1e400,falX],"pid":{pid}}}"#),
            26=>format!(r#"{{"pid":"{pid}\n\u0000\t\u0001\u0301"}}"#),
            27=>format!(r#"[{pid},{{}}]"#),
            28=>format!(r#"{{"expires":[{expiry}]}}"#),
            29=>format!(r#""{pid}""#),
            30=>format!(r#"[{pid},"{}"]"#,"q".repeat((i%319) as usize)),
            31=>{
                let c=char::from_u32(seed%0x110000).unwrap_or('x');
                serde_json::to_string(&[c.to_string()]).unwrap()
            }
            32=>format!("[{pid},{expiry}{ws}"),
            33=>format!("[{pid},{expiry},{ws}]"),
            34=>format!("[{pid},{expiry},{ws}{seed}00]"),
            35=>format!(r#"{{"pid":{pid},"\u0070id"{ws}:0}}"#),
            36=>format!(r#"{{"expires":{expiry},"expires"{ws}:0}}"#),
            37=>format!(r#"{{"x":{ws}-"#),
            38=>format!(r#"{{"x":{pid}e"#),
            39=>format!(r#"{{"x":{expiry}."#),
            40=>format!(r#"{{"x":[{pid},{ws}]}}"#),
            41=>format!(r#"{{"x":{{"a":{expiry},{ws}}}}}"#),
            42=>format!(r#"{{"x":["\udc00\ud{pid}"#).chars().take(14+(i/48%5) as usize).collect(),
            43=>format!(r#"{{"x":"\udc00\ud80g","pid":{pid}}}"#),
            44=>format!(r#"{{"x":[{pid},{{"a":{expiry},{ws}"#),
            45=>format!(r#"{{"x":["\ud800",[{pid}e+"#),
            46=>format!(r#"{{"x":[{expiry},"\udfff\q"]}}"#),
            47=>format!(r#"{{"x":[{pid},[{expiry},{ws}]]}}"#),
            _=>{
                let n=if i==23 {8192} else {(i%257) as usize};
                format!(r#"{{"x":{}0{},"pid":{pid},"expires":{expiry}}}"#,"[".repeat(n),"]".repeat(n))
            }
        }.into_bytes();
        if let Some(at)=doc.iter().position(|&x| x==b'?'){doc[at]=(i/48) as u8;}
        stack.resize(doc.len(),0);
        let mut result=[0;4];
        let ok=k::lo_process_read_holder(&doc,&mut result,&mut stack).unwrap();
        let expected=serde_json::from_slice::<Holder>(&doc);
        assert_eq!(ok,expected.is_ok(),"case {i} {doc:?}");
        if let Ok(holder)=expected {
            accepted+=1;
            assert_eq!(result[..2],[u64::from(holder.pid),holder.expires],"case {i} {doc:?}");
        } else {
            refused+=1;
            let e=expected.err().unwrap();
            let n=k::lo_process_holder_error(&doc,result[2],result[3],result[0],&mut buf).unwrap();
            let got=std::str::from_utf8(&buf[..n as usize]).unwrap();
            let want=format!("{e}; remove the corrupt cache entry and retry");
            if got!=want {
                differing+=1;
                classes.entry(choice).or_insert_with(||format!("{e} vs {got}"));
                if first.is_none() {first=Some(format!("case {i} {doc:?} Rust {want} K {got}"));}
            }
        }
    }
    // Edit a corpus of valid and invalid holders: every truncation and
    // every single byte replaced, inserted or removed, then random runs
    // of one to four such edits. Results and refusal texts must agree.
    let corpus=[r#"{"pid":12,"expires":345}"#,"[12,345]",r#"{"expires":3,"\u0070id":4}"#,
        r#"{"x":[1e400,[],null,{"a":"b\n"}],"pid":1,"expires":2}"#,r#"{"x":"\ud800\udc00","pid":1,"expires":2}"#,
        r#" { "pid" : 1 , "expires" : 2 } "#,"[1,\n 2]\n",r#"{"x":-1.5e-3,"y":true,"z":false,"pid":7,"expires":8}"#,
        r#"{"x":{"a":[1,{"b":null}]},"pid":4294967295,"expires":18446744073709551615}"#,
        "[4294967296,0]",r#"{"pid":1,"pid":2}"#,r#""s""#,"123","null"];
    let alphabet:&[u8]=b"{}[],:\"\\ \n\t0123456789-+.eEtfnulrsxa/b\xff\x00\x7f";
    let fuzzed=std::cell::Cell::new(0u64);
    let mut rng=0x9e3779b9u64;
    let mut compare=|doc:&[u8]|{
        fuzzed.set(fuzzed.get()+1);
        stack.resize(doc.len(),0);
        let mut result=[0;4];
        let ok=k::lo_process_read_holder(doc,&mut result,&mut stack).unwrap();
        let expected=serde_json::from_slice::<Holder>(doc);
        assert_eq!(ok,expected.is_ok(),"fuzz {doc:?}");
        match expected {
            Ok(holder)=>{accepted+=1; assert_eq!(result[..2],[u64::from(holder.pid),holder.expires],"fuzz {doc:?}");}
            Err(e)=>{
                refused+=1;
                let n=k::lo_process_holder_error(doc,result[2],result[3],result[0],&mut buf).unwrap();
                let got=String::from_utf8_lossy(&buf[..n as usize]).into_owned();
                let want=format!("{e}; remove the corrupt cache entry and retry");
                if got!=want {
                    differing+=1;
                    classes.entry(1000).or_insert_with(||format!("{e} vs {got}"));
                    if first.is_none() {first=Some(format!("fuzz {doc:?} Rust {want} K {got}"));}
                }
            }
        }
    };
    for doc in corpus {
        let d=doc.as_bytes();
        for cut in 0..=d.len() {compare(&d[..cut]);}
        for at in 0..d.len() {
            for &c in alphabet {
                let mut m=d.to_vec(); m[at]=c; compare(&m);
                let mut m=d.to_vec(); m.insert(at,c); compare(&m);
            }
            let mut m=d.to_vec(); m.remove(at); compare(&m);
        }
    }
    let exhaustive=fuzzed.get();
    while fuzzed.get()<exhaustive+1_000_000 {
        rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let mut d=corpus[(rng>>33) as usize%corpus.len()].as_bytes().to_vec();
        for e in 0..1+(rng>>20)%4 {
            let r=rng.rotate_left((e*13) as u32);
            if d.is_empty() {break}
            let at=(r>>8) as usize%d.len();
            let c=alphabet[(r>>40) as usize%alphabet.len()];
            match r%4 {0=>d[at]=c,1=>d.insert(at,c),2=>{d.remove(at);},_=>d.truncate(at)}
        }
        compare(&d);
    }
    drop(compare);
    let fuzzed=fuzzed.get();
    let report=serde_json::json!({"fuzzed":fuzzed,"exhaustive_edits":exhaustive,"documents":accepted+refused,"paths":paths,"messages":messages,"no_parent":no_parent,"accepted":accepted,"refused":refused,
        "classes":classes,"message_differences":differing,"first_difference":first});
    std::fs::write(std::env::var("LO_HOLDER").unwrap(),report.to_string()).unwrap();
}
