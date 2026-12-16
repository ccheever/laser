#![allow(dead_code)]
use exact_core_plan::AdmissionSite;
use exact_plan::{BindingsId, HandlersId, NodesId, ResourcesId, StrId};
use std::{collections::{BTreeMap,BTreeSet},hint::black_box,time::Instant};
mod k { include!(env!("XCLI_BINDINGS")); }
mod client {
    use super::*;
    include!("site_map.rs");

    pub fn mapped(input: &[(String,Option<AdmissionSite>)]) -> Vec<(String,Vec<u32>)> {
        let mut map=Sites::new();
        for (name,site) in input {map.add(name,*site)}
        let mut entries=vec![];
        let mut raw=&map.names[..map.map.bytes as usize];
        for index in 1..=map.map.keys {
            let n=u32::from_le_bytes(raw[..4].try_into().unwrap()) as usize;
            let name=std::str::from_utf8(&raw[4..4+n]).unwrap().to_owned();
            entries.push((name,map.ids(index)));
            raw=&raw[4+n..];
        }
        assert!(raw.is_empty());
        entries.sort();
        entries
    }
    pub fn original(input: &[(String,Option<AdmissionSite>)]) -> Vec<(String,Vec<u32>)> {
        let mut map=BTreeMap::<String,BTreeSet<AdmissionSite>>::new();
        for (name,site) in input {
            let set=map.entry(name.to_owned()).or_default();
            if let Some(id)=site {set.insert(*id);}
        }
        map.into_iter().map(|(name,ids)|(name,ids.into_iter().flat_map(site_id).collect())).collect()
    }
}
fn batch(seed:&mut u64,n:usize,keys:u32)->Vec<(String,Option<AdmissionSite>)> {
    let mut next=||{
        *seed^=*seed<<13;*seed^=*seed>>7;*seed^=*seed<<17;
        *seed as u32
    };
    let mut rows=vec![];
    for i in 0..n {
        let number=next()%keys;
        let name=match number {
            0=>String::new(),1=>"node.text".into(),2=>"node.tex".into(),
            3=>"λ\0💡".into(),4=>"p".repeat(257),_=>format!("key/{number}")
        };
        let a=if i%23==0 {u32::MAX} else {next()%16};
        let b=next();
        let id=match next()%8 {
            0=>Some(AdmissionSite::Node(NodesId(a))),
            1=>Some(AdmissionSite::Handler(NodesId(a),HandlersId(b))),
            2=>Some(AdmissionSite::ModuleSource(StrId(a))),
            3=>Some(AdmissionSite::Send(StrId(a))),
            4=>Some(AdmissionSite::Binding(BindingsId(a))),
            5=>Some(AdmissionSite::NodeBinding(NodesId(a),BindingsId(b))),
            6=>Some(AdmissionSite::Resource(ResourcesId(a))),
            _=>None
        };
        rows.push((name,id));
    }
    rows
}
fn main(){
    let mut seed=0x9e3779b97f4a7c15;
    let args:Vec<_>=std::env::args().collect();
    if args.len()>1 {
        let (n,keys,trials)=match &*args[1]{
            "small"=>(12,4,2048), "spread"=>(256,64,96), "repeat"=>(256,1,96),_=>unreachable!()
        };
        let rows=batch(&mut seed,n,keys);
        let begin=Instant::now();
        for _ in 0..trials {
            black_box(if args[2]=="adapter"{client::mapped(black_box(&rows))}else{client::original(black_box(&rows))});
        }
        println!("{} {}",begin.elapsed().as_nanos(),trials*n);
        return
    }
    let mut changed=0;
    let control=std::env::var_os("XCLI_CONTROL").is_some();
    let count=if control{32}else{15625};
    let mut events = 0;
    for i in 0..count{
        let rows=batch(&mut seed,64,i%19+1);
        events += rows.len();
        let expected=client::original(&rows);
        let actual=client::mapped(&rows);
        if control {changed+=usize::from(expected!=actual)}
        else {assert_eq!(expected,actual,"map {i}")}
    }
    println!("{} {}",events,changed);
}
