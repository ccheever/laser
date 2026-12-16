#![allow(dead_code)]
use contract::snapshot::{STATE_SLOT,shape_digest,state_schema};
use exact_plan::*;
mod transport;
mod schema { include!("abi/activity_schema.rs"); }
mod ts { include!("abi/declarations.rs"); }
include!("ts_body.rs");
fn record(_: &Plan,_:&str,_:Option<Vec<u8>>) {unreachable!()}
fn main() {
    let limit=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut seed=5147u32;
    let mut p=fixtures().0;
    let slot=p.slots.iter().position(|s|s.owner.is_none()&&p.str(s.name)==STATE_SLOT).unwrap();
    p.types.clear();
    p.fields.clear();
    for kind in TypeKind::ALL {
        p.types.push(TypesRow{kind,name:StrId(0),elem:None,fields:FieldsRange::default()});
    }
    let names=["field", "ba\nk", "a\u{1f}z", "x\u{2028}y", "", "a雪\"b", "\\ü", "z", "A","é", "a","0"];
    let first=p.strings.len() as u32;
    for s in names {p.strings.push(s);}
    for i in 0..6 {p.fields.push(FieldsRow{name:StrId(first+i),ty:TypesId(0)});}
    let mut stack=[0;2048];
    let mut rows=[0;3072];
    let mut buf=[0;8192];
    let mut dst=[0;8192];
    let mut order=[0;512];
    let mut tmp=[0;512];
    let mut digest=[0;64];
    for i in 0..limit {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        for (j,f) in p.fields.iter_mut().enumerate() {
            f.name=StrId(first+(seed.wrapping_add(j as u32)%12));
            f.ty=TypesId((seed.rotate_left(j as u32*3)>>21)%6);
        }
        p.types[2].fields.start=3;
        p.types[2].fields.len=seed%4;
        p.types[6].fields.len=(seed>>4)%4;
        p.types[4].elem=Some(TypesId((seed>>6)%4));
        p.types[5].elem=Some(TypesId((seed>>10)%5));
        let ty=TypesId(if i%2==0 {6} else {(seed>>17)%7});
        p.slots[slot].ty=ty;
        let (words,text)=transport::plan(&p);
        let expected=serde_json::to_vec(&state_schema(&p)).unwrap();
        let size=schema::cli_state_schema(&words,&text,ty.0,&mut stack,&mut rows,&mut buf,
                                           &mut order,&mut tmp,&mut dst).unwrap();
        assert_eq!(size,expected.len() as i64,"case {i}, seed {seed}, type {ty:?}");
        assert_eq!(&dst[..expected.len()],&expected,"case {i}, seed {seed}");
        let hash=shape_digest(&p);
        assert_eq!(schema::cli_shape_digest(&expected,&mut digest).unwrap(),64);
        assert_eq!(&digest,hash.as_bytes(),"case {i}, seed {seed}");
        let name=names[i%names.len()];
        let expected=declaration(&p,ty,name,&hash);
        let size=ts::cli_activity_declarations(&words,&text,ty.0,name.as_bytes(),&digest,&mut stack,&mut dst).unwrap();
        assert_eq!(size,expected.len()as i64,"case {i}, seed {seed}");
        assert_eq!(&dst[..expected.len()],expected.as_bytes(),"case {i}, seed {seed}");
    }
    println!("{limit}");
}
