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
    assert!(lease.check().unwrap_err().contains("expired"));
    for text in ["", r#"{"pid":7,"expires":40}"#, r#"{"expires":0,"pid":4294967295}"#,
        r#"{"other":[1,null],"\u0070id":1,"expires":18446744073709551615}"#,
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
    for (doc,child,err) in [("",false,0),("[build]\nrustflags=['x']",false,0),
        ("include='f'",true,0),("include=['missing','f']",true,0),
        ("[[include]]\npath='f'\noptional=true",true,0),
        ("include=7",false,84),("bad=",false,83)] {
        let mut parts=Vec::new();
        let mut entry=|tag,path,data| parts.extend([tag,path,data]);
        entry("path","/h/config.toml","");
        entry("file","/h/config.toml",doc);
        if child {
            entry("path","/h/f","");
            entry("file","/h/f","include='config.toml'");
            entry("path","/h/config.toml","");
        }
        let hash=crate::tree::digest(parts.iter().map(|s|s.as_bytes()));
        rows.push(json!(["config",doc,child,err,hash]));
    }
    std::fs::write(std::env::var("LO_VECTORS").unwrap(),
        serde_json::to_string_pretty(&rows).unwrap()).unwrap();
}
