#![allow(dead_code)]
#[path="ordkeys_def.rs"]
mod paged_index;
use paged_index::Index;
use std::cell::Cell;
use std::cmp::Ordering;
include!("labelled.rs");

thread_local! {
    static TRACE: Cell<(u32,u64)> = const { Cell::new((0,0)) };
}
#[derive(Clone,Copy,PartialEq,Eq)]
struct Observed(Labelled);
impl PartialOrd for Observed {
    fn partial_cmp(&self,other:&Self)->Option<Ordering> {Some(self.cmp(other))}
}
impl Ord for Observed {
    fn cmp(&self,other:&Self)->Ordering {
        TRACE.with(|trace| {
            let (n,mut h)=trace.get();
            for field in [self.0.id,self.0.label,other.0.id,other.0.label] {
                h=h.wrapping_mul(65599).wrapping_add(u64::from(field));
            }
            trace.set((n+1,h));
        });
        self.0.cmp(&other.0)
    }
}
fn main() {
    let mut map=Index::new();
    let mut commands=Vec::new();
    for i in 0..79u32 {commands.push((0,(i*37)%79,7+i));}
    for id in [0,78,43,12,16,32,55,80] {
        for op in [0,3,2,3,1,3,0,3] {commands.push((op,id,256+id+op));}
    }
    for (i,(op,id,label)) in commands.into_iter().enumerate() {
        let key=Observed(Labelled{id,label});
        let slot=1000+i as u32;
        eprintln!("{op}\n{id}\n{label}\n{slot}");
        TRACE.with(|t|t.set((0,0)));
        let old=match op {
            0=>map.insert_if_absent(key,slot),
            1=>map.remove_entry(&key).map(|p|p.1),
            2=>{map.update_slot(&key,slot);None},
            3=>map.get(&key).map(|p|*p.1),
            _=>unreachable!(),
        };
        let (count,hash)=TRACE.with(|t|t.get());
        let present=map.get(&key);
        println!("{count}\n{hash}");
        println!("{}",old.map_or(u64::MAX,u64::from));
        println!("{}",present.map_or(u64::MAX,|p|u64::from(p.0.0.label)));
        println!("{}",present.map_or(u64::MAX,|p|u64::from(*p.1)));
    }
}
