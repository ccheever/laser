#![allow(dead_code)]
use contract::{Activity,snapshot::{compile_activity,shape_digest}};
use exact_plan::*;
use serde_json::json;
use contract_syntax::Span;
include!("activity_inputs.rs");
include!("placement_table.rs");
type CompileError = &'static str;
fn refusal(id:&'static str,_:&str,_:Span)->CompileError {id}
include!("slot_body.rs");
fn words(ids: &[u32])->String {ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",")}
fn record(mut p:Plan) {
    p.activity_slots.clear();
    let (nodes,offsets,text)=placement_table(&p);
    let result=match placements(&mut p) {
        Ok(())=>words(&p.activity_slots.iter().flat_map(|r|[r.name.0,r.root.0]).collect::<Vec<_>>()),
        Err(e)=>{assert_eq!(e,["snapshot-placement"]); assert!(p.activity_slots.is_empty()); "-4".to_owned()}
    };
    println!("{}\t{}\t{}\t{result}",words(&nodes),words(&offsets),text.iter().map(|b|format!("{b:02x}")).collect::<String>());
}
fn main() {
    let (mut p,_,nested,_)=fixtures();
    record(p.clone());
    record(nested);
    let root=p.activity_slots[0].root.0 as usize;
    let mut short=p.clone();
    short.nodes.to_mut()[root].arm=Some(ArmsId(0));
    record(short);
    let mut long=p.clone();
    long.nodes.to_mut()[0].parent=Some(NodesId(0));
    record(long);
    p.strings=Default::default();
    record(p.clone());
    for key in ACTIVITY_PLACEMENTS.into_iter().rev() {
        p.strings.push(key);
        p.strings.push(key);
    }
    record(p.clone());
    p.strings=Default::default();
    for key in ["","minimal","lockScreen!","expanded.leading","lockScreen"] {p.strings.push(key);}
    record(p);
}
