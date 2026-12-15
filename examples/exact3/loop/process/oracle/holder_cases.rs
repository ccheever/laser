// Compiled only beside the pinned lease::Holder, never in the adapter.
#[test]
fn lo_generated_holder() {
    use crate::lo_generated_k::ffi as k;
    let mut seed=0x632b093du32;
    let mut accepted=0;
    let mut refused=0;
    let mut differing=0;
    let mut first=None;
    let mut classes=std::collections::BTreeMap::new();
    let mut stack=Vec::new();
    let mut buf=[0;256];
    for i in 0..1_000_000u32 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let pid=seed;
        let expiry=(u64::from(seed)<<32)|u64::from(i);
        let choice=i%24;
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
            _=>{
                let n=if i==23 {8192} else {(i%257) as usize};
                format!(r#"{{"x":{}0{},"pid":{pid},"expires":{expiry}}}"#,"[".repeat(n),"]".repeat(n))
            }
        }.into_bytes();
        if let Some(at)=doc.iter().position(|&x| x==b'?'){doc[at]=(i/24) as u8;}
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
    let report=serde_json::json!({"accepted":accepted,"refused":refused,
        "classes":classes,"message_differences":differing,"first_difference":first});
    std::fs::write(std::env::var("LO_HOLDER").unwrap(),report.to_string()).unwrap();
}
