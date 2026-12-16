#![allow(dead_code,unused_imports)]
use std::{collections::{HashMap,VecDeque},time::Instant,hint::black_box};
use serde_json::{Value,json};
use exact_forma::Op;
mod fs_history {include!("history_abi/history.rs");}
include!("history_reference.rs");
include!("history.rs");

fn time(k:bool)->u128 {
    let name="345-000abc".to_owned();
    let mut model=Reference {issued:HashMap::new(),order:VecDeque::new(),session:name.clone(),next:0,client:None};
    let planned=Planned{files:vec![("app.forma".into(),"source".into(),
        vec![Op::Restore{line:22,remove:1,lines:vec!["  gap = 8px".into()],newline:true}])]};
    let after=vec![("app.forma".to_owned(),"a".repeat(64))];
    let begin=Instant::now();
    let mut h=k.then(||history(name));
    for i in 0..4096 {
        let input=black_box(after.clone());
        let (id,got)=if let Some(owner)=h.as_mut(){
            let key=hold(owner,&input,black_box(&planned.files));
            let v=borrow_inverse(owner,&key).unwrap();
            (key,v)
        }else{
            let key=model.issue(black_box(&planned),input);
            let v=model.issued.get(&key).unwrap().clone();
            (key,v)
        };
        assert_eq!(id,format!("inv-345-000abc-{}",i+1));
        assert_eq!(got.after,after);
        assert_eq!(got.ops[0].1,planned.files[0].2[0]);
        black_box(got);
    }
    if let Some(owner)=h.as_mut(){
        assert_eq!(owner.select(0,b"inv-345-000abc-3840",false).unwrap(),0);
        assert_ne!(owner.select(0,b"inv-345-000abc-3841",false).unwrap(),0);
    }else{
        assert!(!model.issued.contains_key("inv-345-000abc-3840") && model.issued.contains_key("inv-345-000abc-3841"));
    }
    drop(h);
    drop(model);
    begin.elapsed().as_nanos()
}

fn main(){
    let arm=std::env::args().nth(1);
    for pair in 0..12{
        if let Some(which)=&arm {println!("{}",time(which=="k"));continue}
        let first=time(pair%2==1);
        let second=time(pair%2==0);
        let control=time(false);
        let (rust,k)=if pair%2==0{(first,second)}else{(second,first)};
        println!("{pair},{rust},{k},{control}");
    }
}
