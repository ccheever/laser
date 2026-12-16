#![allow(dead_code)]
use contract::{Manifest,native::Bound};
use std::{hint::black_box,time::Instant};
#[path="abi/words.rs"] mod words_abi;
#[path="adapter/words.rs"] mod adapter;
#[path="abi/packages.rs"] mod packages;
#[path="abi/slot.rs"] mod slot;
#[path="abi/source.rs"] mod source;
mod contract_lower {pub mod dataset {
// DATASET
}}
// PROJECTION
fn render(bound:&[Bound])->String {
    // RENDER
    text
}
fn measure<T:std::fmt::Debug+Eq>(name:&str,n:usize,rust:impl Fn()->T,k:impl Fn()->T) {
    assert_eq!(rust(),k());
    let arms:[&dyn Fn()->T;3]=[&rust,&rust,&k];
    for round in 0..18 {
        let mut times=[0;3];
        for j in 0..3 {
            let i=(j+round)%3;
            let f=black_box(arms[i]);
            let start=Instant::now();
            for _ in 0..n {black_box(f());}
            times[i]=start.elapsed().as_nanos();
        }
        if round>=3 {println!("{name} {} {} {}",times[0],times[1],times[2]);}
    }
}
fn main(){
    let class="api::events::Control1";
    measure("class",100000,
        ||black_box(class).split("::").all(|part|{
            part.starts_with(|c:char|c.is_ascii_alphabetic()||c=='_')
                && part.chars().all(|c|c.is_ascii_alphanumeric()||c=='_')
        }),
        ||slot::cli_native_class(black_box(class).as_bytes()).unwrap());
    let ext="reader-viewé";
    measure("module",20000,
        ||format!("exact_package_{}",black_box(ext).replace(|c:char|!c.is_ascii_alphanumeric(),"_")),
        ||{
            let mut out=vec![0;14+ext.len()];
            let size=packages::cli_native_module(black_box(ext).as_bytes(),&mut out).unwrap();
            out.truncate(usize::try_from(size).unwrap());
            String::from_utf8(out).unwrap()
        });
    let bound=vec![Bound{extension:ext.into(),root:"/fixture/lib.rs".into(),class:class.into()}];
    let size=render(&bound).len();
    println!("source_bytes {size}");
    measure("source",5000,||render(black_box(&bound)),||{
        let mut wire=Vec::new();
        for b in black_box(&bound) {
            for s in [&b.extension,&b.root.display().to_string(),&b.class] {
                wire.extend_from_slice(&(s.len() as u32).to_le_bytes());
                wire.extend_from_slice(s.as_bytes());
            }
        }
        let mut out=vec![0;1024];
        let n=source::cli_rust_packages(&wire,&mut out).unwrap();
        out.truncate(usize::try_from(n).unwrap());
        String::from_utf8(out).unwrap()
    });
    let mut m=Manifest::default();
    m.json=serde_json::json!({"hatches":{"detail-list":["ios","linux"],"self":["linux"],"other":["web"]}});
    println!("json_bytes {}",m.json["hatches"].to_string().len());
    assert_eq!(contract::native::hatches_on(&m,"linux"),hatches_on(&m,"linux"));
    measure("manifest",2000,||hatches_on(black_box(&m),"linux"),
        ||adapter::names(black_box(&m),3,"linux"));
}
