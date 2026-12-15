// Compiled as a test-only child of provenance in a scratch copy.
use super::*;
use std::os::unix::ffi::OsStrExt;
use serde_json::{json, Value};

#[test]
fn web_records_harvest() {
    let mut cases: Vec<Value> = Vec::new();
    let mut names = vec![b"assets/one.svg".to_vec(), b"app.contract".to_vec(),
                         br"assets\one.svg".to_vec(), vec![], vec![0xff, 0x80, b'a', 0xe2, 0x82],
                         "💧/é".as_bytes().to_vec()];
    let mut seed = 41u32;
    for len in 0..24 {
        names.push((0..len).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 24) as u8
        }).collect());
    }
    for raw in names {
        let path = Path::new(std::ffi::OsStr::from_bytes(&raw));
        cases.push(json!(["key", raw, key(path)]));
    }
    for text in ["", "\n", "a\r\n🐦é\n\nlast", "a\r\n🐦é\n\nlast\n"] {
        let lines = Lines::new(text);
        let mut spans = Vec::new();
        for line in 0..=6 {
            for col in 0..=text.len() as u32 + 1 {
                for (end, last) in [(line, col+1), (line+1, 2), (1,1)] {
                    let at = [line,col,end,last];
                    let r = lines.range("source",at);
                    spans.push([line,col,end,last,r.start as u32,r.end as u32,r.line as u32,r.column as u32]);
                }
            }
        }
        cases.push(json!(["lines",text,spans]));
    }
    use crate::diagnostic as d;
    for (tag,id) in [d::STATIC,d::REGION_FALLBACK,d::REPEATED,d::CREDENTIAL_ADDRESS,
                     d::INPUT,d::URL_CONTINUITY,d::IO,d::USAGE].into_iter().enumerate() {
        let msg = "é🐦\n\"x\"\u{0}";
        let fix = "one\\two";
        let result = serde_json::to_string(&d::refusal(id,msg,fix)).unwrap();
        cases.push(json!(["diagnostic",tag,id.name,id.title,msg,fix,result]));
    }
    for msg in ["", "bad 💧\n\"\\\u{1f}"] {
        cases.push(json!(["usage",msg,env!("CARGO_PKG_VERSION"),serde_json::to_string(&d::usage(msg)).unwrap()]));
        cases.push(json!(["refusal",msg,serde_json::to_string(&crate::build_record::refusal(msg)).unwrap()]));
    }
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path();
    let entry = app.join("entry");
    let other = app.join("other");
    std::fs::write(&entry, "ab\n🐦é\nc").unwrap();
    for (pass,id,msg,explicit) in [
        ("app","app.bad","/a: /b: fix",false), ("app","app.bad","/: ",true),
        ("app","app.none","no: prefix",false), ("app","x","/a",false),
        ("parse","x","invalid",false), ("parse","contract-module-target-unsupported","bad module",false),
        ("parse","x","invalid",true)] {
        let err = contract::CompileError {pass,id:id.into(),message:msg.into(),span:contract_syntax::Span::at(2,3,7,0),
            file:explicit.then(||other.clone().into_boxed_path()),related:Box::new([])};
        let d = d::compiler_refusal(err,&entry,app);
        cases.push(json!(["compiler",pass,id,msg,explicit,serde_json::to_string(&d).unwrap()]));
    }
    std::fs::write(std::env::var("WEB_VECTORS").unwrap(), serde_json::to_vec(&cases).unwrap()).unwrap();
}
