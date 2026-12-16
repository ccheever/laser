use std::collections::{VecDeque,HashMap};
use serde_json::{json,Value};
struct Issued{after:u32,ops:Vec<()>}
struct Server{
    client:Option<String>,
    issued:HashMap<String,Issued>,order:VecDeque<String>,
    session:String,next:u64
}
include!("history_body.rs");
fn main(){
    for line in std::fs::read_to_string("history.ndjson").unwrap().lines(){
        let mut s=Server{client:None,issued:HashMap::new(),order:VecDeque::new(),session:"6-a1".into(),next:0};
        let commands:Vec<Value>=serde_json::from_str(line).unwrap();
        let mut trace=vec![];
        for cmd in commands {
            match cmd[0].as_str().unwrap(){
                "hello"=>trace.push(match s.hello(&cmd[1]){
                    Ok(_)=>json!(null),Err(_)=>json!(-2)
                }),
                "write"=>trace.push(match s.writer(&cmd[1]){
                    Ok(v)=>json!(v),Err(e) if e["message"].as_str().unwrap().starts_with("a write")=>json!(-3),Err(_)=>json!(-2)
                }),
                "id"=>{s.next=cmd[1].as_u64().unwrap();trace.push(json!(s.issue(1)));},
                kind=>{
                    let before=s.issued.iter().map(|(k,v)|(k.clone(),v.after)).collect::<Vec<_>>();
                    let a=cmd[1].as_u64().unwrap();
                    if kind=="issue" {
                        s.next+=a;
                        s.issue(cmd[2].as_u64().unwrap() as u32);
                    }else{
                        s.finish(format!("inv-{}-{a}",s.session),cmd[2].as_bool().unwrap());
                    }
                    let gone=before.iter().find(|(k,_)|!s.issued.contains_key(k)).map_or(0,|(_,n)|*n);
                    assert_eq!(s.order.len(),s.issued.len());
                    let first=s.order.front().map_or(0,|k|s.issued[k].after);
                    let last=s.order.back().map_or(0,|k|s.issued[k].after);
                    trace.push(json!([s.next,s.order.len(),gone,first,last]));
                }
            }
        }
        println!("{}",json!(trace));
    }
}
