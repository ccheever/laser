#![allow(dead_code)]
mod k {
    include!("abi/manual.rs");
}
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
include!("staged_decl.rs");
include!("ad_incoming.rs");
fn original(reply: bool, s: &str) -> Result<Value, String> {
    if reply {
        let r: Value = serde_json::from_str(s).map_err(|e| e.to_string())?;
        let (a, b) = (r["id"].as_str(), r["deleteToken"].as_str());
        Ok(json!([u32::from(a.is_some())+2*u32::from(b.is_some()),{"id":a,"deleteToken":b}]))
    } else {
        let v: StagedEnvelope = serde_json::from_str(s).map_err(|e| e.to_string())?;
        Ok(json!(v))
    }
}
fn new(reply: bool, s: &str) -> Result<Value, String> {
    if reply {
        incoming_response(s).map(|v| json!(v))
    } else {
        incoming_stage(s).map(|v| json!(v))
    }
}
fn main() {
    let raw = r#"{"payload":{"tier":2,"a":[true,null,5]},"secretMatches":7,"highEntropyHits":13,"payloadSha256":"hash\nβ"}"#;
    let reply = r#"{"id":"β","deleteToken":"demo"}"#;
    if let Some(arg) = std::env::args().nth(1) {
        let f = if arg == "k" { new } else { original };
        let mut n = 0;
        let t = std::time::Instant::now();
        for _ in 0..5000 {
            n += std::hint::black_box(f(false, raw).unwrap())["payloadSha256"]
                .as_str()
                .unwrap()
                .len();
            n += std::hint::black_box(f(true, reply).unwrap())[0]
                .as_u64()
                .unwrap() as usize;
        }
        println!("{} {n}", t.elapsed().as_nanos());
        return;
    }
    let mut v = vec![raw.into(), reply.into()];
    for s in [
        "{}",
        "",
        "]",
        "null",
        "true",
        "false",
        "7",
        "-8",
        "1.0",
        "1e9999",
        "[]",
        "[1,]",
        "[{}]",
        "[] true",
        "{}",
        r#"{"id":"abc","id":null,"deleteToken":"present"}"#,
        r#"{"id":"abc","id":"β","deleteToken":{"a":0}}"#,
        r#"{"\u0069d":"\ud83d\ude00","deleteToken":""}"#,
        r#"{"id":true,"extra":[false,{},1],"deleteToken":3}"#,
        r#"{"id":"x","deleteToken":"y","deleteToken":[]}"#,
        r#"[null,0,1,""]"#,
        r#"[[],0,1,"x",0]"#,
        r#"[{},0,1]"#,
        r#"[[],0,18446744073709551615,"h"]"#,
        r#"["val",0,18446744073709551616,"h"]"#,
        r#"[{},-1,1,"h"]"#,
        r#"[null,0,1,false]"#,
        r#"[[],1.0,3,"h"]"#,
        r#"[false,0,1,"h"]"#,
        r#"{"id":"\uD800"}"#,
        r#"{"id":"a",}"#,
    ] {
        v.push(s.to_owned())
    }
    for key in [
        "payload",
        "secretMatches",
        "highEntropyHits",
        "payloadSha256",
    ] {
        v.push(raw.replace(key, "other"));
        v.push(raw.replace(&format!("\"{key}\":"), &format!("\"{key}\":1,\"{key}\":")));
    }
    v.push(raw.replace(
        "\"payload\":",
        r#""longerThanTheNameWindow":[{},[],null],"\u0070ayload":"#,
    ));
    for reply in [false, true] {
        for s in &v {
            let a = original(reply, s);
            assert_eq!(a, new(reply, s), "{reply} {s}");
            let mut tape = [0; 4];
            let mut text = vec![0; s.len()];
            let mask = k::xcli_incoming(reply, s.as_bytes(), &mut text, &mut tape).unwrap();
            let payload = if !reply && mask == 15 {
                std::str::from_utf8(received_bytes(s.as_bytes(), tape[0])).unwrap()
            } else {
                ""
            };
            println!("{}", json!([reply, s, a, payload]))
        }
    }
}
