// One test body per process. Preserve the exact bytes supplied by tests,
// including journal fixtures and inputs that never reach Serve::ask.
use serde_json::{json,Value};
use std::io::Write;

fn observe(value: Value) {
    let mut file=std::fs::OpenOptions::new().append(true).create(true).open("seen.jsonl").unwrap();
    writeln!(file,"{value}").unwrap();
}
fn launch<'a,T: AsRef<[&'a str]>>(args:T)->T {
    observe(json!({"argv":args.as_ref()}));
    args
}
fn write<P:AsRef<std::path::Path>,B:AsRef<[u8]>>(path:P,data:B)->std::io::Result<()> {
    let result=std::fs::write(&path,&data);
    observe(json!({"path":path.as_ref(),"data":data.as_ref(),"success":result.is_ok()}));
    result
}
fn answer(request:&Value,v:&Value,events:&[Value]){
    observe(json!({"request":request,"reply":v,"events":events}));
}
