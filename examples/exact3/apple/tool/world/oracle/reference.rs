#![allow(dead_code)]
use std::path::Path;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[path = "build/world_audit.rs"]
mod audit;
mod harvest;
use serde_json::{json,Value};
fn frame<I:IntoIterator<Item=impl AsRef<[u8]>>>(items:I)->Vec<u8>{
    let mut v=vec![];
    for x in items {
        let s=x.as_ref();
        v.extend((s.len() as u32).to_le_bytes());
        v.extend(s);
    }
    v
}
fn emit(op:&str,args:Value,output:Vec<u8>,bad:bool){
    println!("VECTOR{}",json!([op,args,output,bad]));
}
fn record<T>(op:&str,args:Value,r:&Result<T>,write:impl FnOnce(&T)->Vec<u8>){
    emit(op,args,match r {Ok(v)=>write(v),Err(e)=>e.to_string().into_bytes()},r.is_err());
}
include!("abi/world.rs");
mod bench;
