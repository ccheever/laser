#![allow(dead_code)]
use exact_game_core::{data, Data, Identity, LoadError, Registration};
use data::{DecodeError, Migration, Shape, Wire};
include!("paths_def.rs");

fn kind(shape: &Shape) -> u64 {
    if *shape == bool::shape() { 1 }
    else if *shape == u32::shape() { 2 }
    else if *shape == u64::shape() { 3 }
    else if matches!(shape,Shape::Record(_)) { 6 }
    else { panic!("unexpected shape") }
}
fn emit(row: &[u64]) { for w in row {println!("{w}");} }
fn main() {
    let named=data::record_id(&Fields::shape());
    let current=Identity{logic:9,content:91};
    let mut reg=Registration::new();
    let paths = [
        vec![(3,0,0),(4,0,0),(1,90,91),(0,91,0),(1,91,92)],
        vec![(5,named,named),(1,named,90),(1,90,92)],
        vec![(4,0,0),(1,0,200)],
        vec![(1,90,named),(5,named,named),(0,0,0)],
        vec![(3,0,0),(3,0,0)],
        vec![],
    ];
    eprintln!("{named}");
    for (i,ops) in paths.iter().enumerate() {
        let saved=Identity{logic:i as u64,content:100+i as u64};
        eprintln!("{}\n{}\n{}",saved.logic,saved.content,ops.len());
        let steps:Vec<_>=ops.iter().map(|&(op,a,b)|{
            eprintln!("{op}\n{a}\n{b}");
            match op {
                0=>data::dropped(a),
                1=>data::renamed(a,b),
                3=>data::migrate::<u32,u64>(|n|Some(n.into())),
                4=>data::migrate::<u64,u32>(|n|n.try_into().ok()),
                5=>data::migrate::<Fields,Fields>(|_|Some(Fields{paused:true,allow:false})),
                _=>unreachable!(),
            }
        }).collect();
        reg=reg.continues(current,saved,steps.clone());
        emit(&[reg.continued_identities().count() as u64,reg.accepts_identity(saved,current) as u64,
               reg.continuation_target(saved).unwrap().content]);
        for (id,mut old) in [(0,u32::shape()),(0,u64::shape()),(0,bool::shape()),
                           (named,Fields::shape()),(90,Fields::shape()),(777,Fields::shape())] {
            if let Shape::Record(r)=&mut old {r.id=id;}
            eprintln!("{id}\n{}",kind(&old));
            let Ok(mut p)=Plan::new(id,&old,&steps,&Schema) else {emit(&[0;10]);continue};
            let mut offsets=0_u64;
            for (s,_) in &p.steps {
                let j=steps.iter().position(|m|std::ptr::eq(*s,m)).unwrap();
                offsets=offsets*10+(j+1) as u64;
            }
            let mut row=vec![1,p.id,p.steps.len() as u64,p.removed as u64,kind(&p.now),
                            p.steps.iter().any(|(s,_)|s.is_typed()) as u64,offsets];
            for target in [u32::shape(),u64::shape(),Fields::shape()] {
                row.push(p.finish::<false>(target).is_ok() as u64);
            }
            emit(&row);
        }
    }
}
