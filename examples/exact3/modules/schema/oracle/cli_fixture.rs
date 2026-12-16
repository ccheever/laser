// Run only in the pinned scratch tree. This is the display loan consumed
// by cli/admission/inspect.lsrk, alongside the typed release row.
#![allow(dead_code, unused_imports)]
use exact_module_schema::*;
use serde_json::{json, Value};
use std::io::{self,BufRead};
#[path="rows.inc"] mod rows;
use rows::Loan;
fn word(b:&mut Vec<u8>,n:usize) { b.extend(u32::try_from(n).unwrap().to_le_bytes()) }
fn text(b:&mut Vec<u8>,s:&str) { word(b,s.len()); b.extend(s.as_bytes()); }
fn hex(v:&[u8])->String {v.iter().map(|n|format!("{n:02x}")).collect()}
fn main(){
    for line in io::stdin().lock().lines(){
        let (mode,src):(String,String)=serde_json::from_str(&line.unwrap()).unwrap();
        if mode=="manifest" {
            let err=serde_json::from_str::<Value>(&src).err().map(|e|{
                let first=src.split_inclusive('\n').take(e.line()-1).map(str::len).sum::<usize>();
                json!([e.to_string(),first+e.column()])
            });
            println!("{}", json!(err));
            continue;
        }
        let Ok(r)=serde_json::from_str::<local::Release>(&src) else {println!("null");continue};
        let mut b=vec![];
        text(&mut b,&r.surface.artifact_id);
        word(&mut b,r.surface.entries.len());
        for e in &r.surface.entries {
            for t in [&e.package_id,&e.symbol_kind,&e.symbol_name] {text(&mut b,t);}
            word(&mut b,e.view_commands.len());
            for t in &e.view_commands {text(&mut b,t);}
        }
        word(&mut b,r.protocol_routes.len());
        for (k,v) in &r.protocol_routes {text(&mut b,k);text(&mut b,v);}
        word(&mut b,r.grants.len());
        for g in &r.grants {text(&mut b,&json!(g).to_string());}
        println!("{}",json!([hex(&r.ms_bytes()),hex(&b),serde_json::to_string(&r).unwrap()]));
    }
}
