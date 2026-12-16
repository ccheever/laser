#![allow(dead_code)]
use contract::{Activity,snapshot::{compile_activity,shape_digest,state_schema,STATE_SLOT}};
use exact_plan::*;
use serde_json::json;
mod transport;
include!("activity_inputs.rs");
fn hex(s:&[u8])->String { s.iter().map(|x|format!("{x:02x}")).collect() }

fn record(p:&Plan) {
    let root=p.slots.iter().find(|s|s.owner.is_none()&&p.str(s.name)==STATE_SLOT).unwrap().ty;
    let (plan,text)=transport::plan(p);
    let schema=serde_json::to_vec(&state_schema(p)).unwrap();
    println!("{}\t{}\t{}\t{}\t{}",root.0,plan.iter().map(u32::to_string).collect::<Vec<_>>().join(","),
        hex(&text),hex(&schema),shape_digest(p));
}

fn main(){
    let (base,paint,nested,reordered)=fixtures();
    for x in [&base,&paint,&nested,&reordered] {record(x);}
    // Exercise all primitive and enum cases on a small well-founded type graph.
    let mut p=base;
    let slot=p.slots.iter().position(|s|s.owner.is_none()&&p.str(s.name)==STATE_SLOT).unwrap();
    p.types.clear();
    p.fields.clear();
    for kind in TypeKind::ALL {
        p.types.push(TypesRow{kind,name:StrId(0),elem:None,fields:FieldsRange::default()});
    }
    p.types[4].elem=Some(TypesId(1));
    p.types[5].elem=Some(TypesId(4));
    for id in 0..7 {
        p.slots[slot].ty=TypesId(id);
        record(&p);
    }
    for (name,id) in [("last",2),("a\n🚆",5),("z",3),("雪",0)] {
        let i=p.strings.len();
        p.strings.push(name);
        p.fields.push(FieldsRow{name:StrId(i as u32),ty:TypesId(id)});
    }
    p.types[6].fields.len=4;
    record(&p);
}
