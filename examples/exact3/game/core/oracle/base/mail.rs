#![allow(dead_code)]
use exact_game_core::{Data, Tick, Entity, data::{self, fnv1a, DecodeError, Hasher}};
include!("emitted.rs");

fn sample<T: Data>(rows:&[T]) -> (Vec<u32>,Vec<u8>) {
    let mut offsets=Vec::new();
    let mut bytes=Vec::new();
    for row in rows {
        offsets.push(bytes.len() as u32);
        bytes.extend(data::encode(row));
    }
    (offsets,bytes)
}
fn observe<T: Data>(rows:&[T]) {
    let (offsets,bytes)=sample(rows);
    let structure=offsets.iter().fold(0u64,|h,&v| h.wrapping_mul(257).wrapping_add(u64::from(v)));
    let hash=bytes.iter().fold(0u64,|h,&v| h.wrapping_mul(257).wrapping_add(u64::from(v)));
    for word in [rows.len() as u64,bytes.len() as u64,structure,hash] { println!("{word}"); }
}
fn transfer(out:&Outbox, through:u64) {
    let (m,messages)=sample(&out.messages);
    let (c,cues)=sample(&out.cues);
    for n in [through,out.digest,m.len() as u64,c.len() as u64,messages.len() as u64,cues.len() as u64] { eprintln!("{n}"); }
    for v in m.into_iter().chain(c) { eprintln!("{v}"); }
    for v in messages.into_iter().chain(cues) { eprintln!("{v}"); }
    let mut taken=out.clone();
    let mut discarded=out.clone();
    let (m,c)=taken.take(through);
    discarded.discard(through);
    assert_eq!(taken,discarded);
    println!("{}",taken.digest);
    observe(&m);
    observe(&c);
    observe(&taken.messages);
    observe(&taken.cues);
}
fn main() {
    let mut out=Outbox::default();
    transfer(&out,0);
    for tick in [0u64,1,7] {
        let t=Tick(tick);
        for topic in ["", "app/é"] {
            out.message(Message{tick:t,topic:topic.to_owned(),payload:vec![0,255,tick as u8]});
        }
        let entity=Some(Entity{index:u32::MAX,generation:u32::MAX});
        for src in [None,entity,None] {
            out.cue((t,19,src),vec![tick as u8;tick as usize],((false,false),&mut 0));
        }
    }
    for through in [0,1,7,8] { transfer(&out,through); }
    out.discard(8);
    transfer(&out,8);
}
