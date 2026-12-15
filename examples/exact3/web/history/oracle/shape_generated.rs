use serde_json::{Value,json};
use serde::Deserialize;
use std::{collections::BTreeMap,num::NonZeroU32};
mod history_input{
    include!(env!("VIEW"));
    impl Input {pub fn record(&self,_:&str,_:&[u8]){unreachable!()}}
}
include!(env!("TYPES"));
include!("adapter/settings.rs");
include!("shape.rs");
include!(env!("BINDINGS"));
fn main(){
    let seed=0xab74c114u32;
    let mut value=seed;
    let mut next=||{value^=value<<13;value^=value>>17;value^=value<<5;value};
    let mut refused=0;
    let mut count=0;
    let mut dst=vec![0u8;4096];
    for i in 0..1_000_000 {
        let num=next();
        let key=format!("k{num}");
        let name=format!("src{num}");
        let scalar=match next()%13 {
            0=>json!(null),1=>json!(true),2=>json!(-(num as i64)),3=>json!(num as f64+0.25),
            4=>json!(num as u64+4294967296),5=>json!(""),6=>json!([]),7=>json!({}),
            8=>json!(0),9=>json!(num),10=>json!(format!("hi\n\"{name}")),
            11=>json!([name,["a",""]]),_=>json!(format!("α{key}"))
        };
        let mut raw=match next()%14{
            0=>scalar,1=>json!({"version":scalar,"slots":{}}),
            2=>json!({"namespace":scalar,"version":num}),3=>json!({"slots":scalar}),
            4=>json!({"version":num,"slots":{&key:scalar}}),
            5=>json!({"slots":{&key:{"from":scalar}},"version":num}),
            6=>json!({"slots":{&key:{"from":[scalar]}},"version":num}),
            7=>json!({"slots":{&key:{"from":[{"key":scalar}]}},"version":num}),
            8=>json!({"slots":{&key:{"from":[{"key":name,"path":[scalar]}]}},"version":num}),
            9=>json!([name,num,{&key:[[[name,[]]]]}]),
            10=>json!({"version":num,&key:scalar}),
            _=>json!({"version":num,"slots":{"a":{},&key:{"from":[{"key":name,"path":["a","λ",key]}]}}})
        };
        if i%10000==0 {raw=json!({"version":1,"slots":{&key:{"from":[{"key":name,"path":["x".repeat(1024)]}]}}});}
        let input=history_shape(&raw,"example");
        let expected=Settings::history_expected(&raw,"example");
        let got=ffi::web_settings_shape(&input.m,&input.data,&mut dst);
        if got!=Ok(expected.len() as i64) || dst[..expected.len()]!=expected {
            panic!("{i}: {raw} => {:?} vs {got:?} {:?}",String::from_utf8_lossy(&expected),String::from_utf8_lossy(&dst[..expected.len()+5]));
        }
        refused+=expected[0] as u32;
        count+=1;
    }
    println!("{{\"seed\":{seed},\"per_entry\":{count},\"refused\":{refused}}}");
}
