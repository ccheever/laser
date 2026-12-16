#![allow(dead_code)]
use std::{hint::black_box, time::Instant};
type Result<T> = std::result::Result<T,String>;
mod ci {include!(concat!(env!("W"),"/abi/catalogue.rs"));}
include!("adapter/projection.rs");

type Records = (Vec<u8>,Vec<(String,String,String,Vec<u8>)>);

fn rust(raw:&[u8],shipping:bool)->Records {
    let mut root:toml::Table=std::str::from_utf8(raw).unwrap().parse().unwrap();
    let mut packages=root.remove("package").unwrap();
    if let Some(toml::Value::Table(patch))=root.get_mut("patch"){
        patch.remove("unused");
        if patch.is_empty(){root.remove("patch");}
    }
    let common=toml::to_string(&root).unwrap().into_bytes();
    let rows=if shipping {packages.as_array().unwrap().clone()}
        else {std::mem::take(packages.as_array_mut().unwrap())};
    let records=rows.into_iter().map(|mut value|{
        let mut record=if shipping {value.as_table().unwrap().clone()}
            else {std::mem::take(value.as_table_mut().unwrap())};
        record.remove("dependencies");
        let field=|s:&str|record.get(s).map(|v|v.as_str().unwrap()).unwrap_or("").to_owned();
        (field("name"),field("version"),field("source"),toml::to_string(&record).unwrap().into_bytes())
    }).collect();
    (common,records)
}
fn linked(raw:&[u8])->Records{
    let loan=LockProjection::parse(raw).unwrap();
    assert_eq!(loan.status,0);
    (loan.common().to_vec(),loan.records().map(|(n,v,s,d)|(n.to_owned(),v.to_owned(),s.to_owned(),d.to_vec())).collect())
}
fn main(){
    let bytes=std::fs::read(std::path::Path::new(env!("RUST_TREE")).join("Cargo.lock")).unwrap();
    let arm=std::env::args().nth(1).unwrap();
    if arm=="verify" {
        let expected=rust(&bytes,true);
        assert_eq!(rust(&bytes,false),expected);
        assert_eq!(linked(&bytes),expected);
        println!("{}",expected.1.len());
        return
    }
    let start=Instant::now();
    for _ in 0..20 {
        let input=black_box(bytes.as_slice());
        match arm.as_str(){
            "rust"=>{black_box(rust(input,false));},
            "shipping"=>{black_box(rust(input,true));},
            "linked"=>{black_box(linked(input));},
            _=>panic!("invalid arm"),
        }
    }
    println!("{}",start.elapsed().as_nanos());
}
