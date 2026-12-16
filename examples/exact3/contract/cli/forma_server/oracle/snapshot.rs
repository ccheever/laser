use std::collections::BTreeMap;
use std::cell::RefCell;
use std::path::{Path,PathBuf};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
type Snapshot=Vec<(String,String,String)>;
struct Issued{after:Vec<(String,String)>}
struct Server{dir:PathBuf,design:String}
thread_local!{static FILE:RefCell<(u8,Vec<u8>)>=RefCell::default();}
fn read_plain(_: &Path)->Result<Option<Vec<u8>>,String>{
    FILE.with(|x|match &*x.borrow(){
        (0,_)=>Ok(None),
        (1,v)=>Ok(Some(v.clone())),
        (2,_)=>Err("not a plain file".into()),
        _=>Err("read".into())
    })
}
include!("snapshot_body.rs");
fn key(x:u32)->String{format!("{x:08}")}
fn pairs(x:&[u32])->Vec<(String,String)>{
    x.chunks_exact(2).map(|p|(key(p[0]),key(p[1]))).collect()
}
fn main(){
    let dir=PathBuf::from("siblings");
    let server=Server{dir,design:"app.forma".into()};
    for line in std::fs::read_to_string("snapshot.ndjson").unwrap().lines(){
        let v:Value=serde_json::from_str(line).unwrap();
        match v[0].as_str().unwrap(){
            "stale"=>{
                let (write,rows,operations,contracts,files,required,restore):(bool,Vec<u32>,Vec<u32>,Vec<u32>,Vec<u32>,Vec<u32>,Vec<u32>)=serde_json::from_value(v[1].clone()).unwrap();
                let snap=pairs(&rows).into_iter().map(|(f,d)|(f,String::new(),d)).collect::<Snapshot>();
                let ops=operations.into_iter().map(|n|(key(n),())).collect::<Vec<_>>();
                let contract_ops=contracts.into_iter().map(|n|(key(n),())).collect::<Vec<_>>();
                let seen=pairs(&files).into_iter().collect::<BTreeMap<_,_>>();
                let requires=pairs(&required).into_iter().collect::<BTreeMap<_,_>>();
                let issued=Issued{after:pairs(&restore)};
                let numbers=|v:Vec<&String>|v.iter().map(|s|s.parse::<u32>().unwrap()).collect::<Vec<_>>();
                println!("{}",json!([numbers(stale(&snap,write,&ops,&contract_ops,&seen,&requires)),numbers(undo(&snap,&issued))]));
            }
            "file"=>{
                let input:(u8,Vec<u8>)=serde_json::from_value(v[1].clone()).unwrap();
                FILE.with(|x|*x.borrow_mut()=input);
                let out=match server.read_files(v[2].as_bool().unwrap()){
                    Ok(items) if items.is_empty()=>json!([0,""]),
                    Ok(items)=>json!([64,items[0].2]),
                    Err(e)=>{
                        let msg=e["message"].as_str().unwrap();
                        let code=if msg.ends_with("gone"){-2}else if msg.ends_with("plain file"){-3}
                            else if msg.ends_with("UTF-8"){-5}else{-4};
                        json!([code,""])
                    }
                };
                println!("{out}");
            }
            "dir"=>println!("{}",json!(server.others().unwrap())),
            _=>unreachable!()
        }
    }
}
