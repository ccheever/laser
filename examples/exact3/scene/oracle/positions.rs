#![allow(dead_code, unused_imports)]
use std::{io::Write,ops::{Deref,DerefMut}};
type Refused<T> = Result<T,String>;
include!(concat!(env!("TMPDIR"),"/orders.rs"));

#[derive(Clone,Copy)]
struct Entry(exact_scene::Entry);
impl Deref for Entry {
    type Target=exact_scene::Entry;
    fn deref(&self)->&Self::Target {&self.0}
}
impl DerefMut for Entry {
    fn deref_mut(&mut self)->&mut Self::Target {&mut self.0}
}
impl Entry { const BACK_GUARDED:u32=1<<31; }
include!(concat!(env!("RUST_TREE"),"/scene/src/presented_stack.rs"));

fn main(){
    let mut dst=std::fs::File::create("positions.bin").unwrap();
    let mut put=|x:u64|dst.write_all(&x.to_le_bytes()).unwrap();
    for visits in [(1..=8).collect::<Vec<_>>(),(1..=64).collect(),vec![],
                   vec![0,12,24,12,u64::MAX,0x100000001]] {
        let roots=std::collections::BTreeSet::from([1]);
        let stack=PresentedStack{route:1,visits:&visits,roots:&roots};
        let mut steps=0;
        let index=stack.index_counted(||steps+=1).unwrap();
        put(visits.len() as u64);
        for &v in &visits {put(v)}
        put(steps);
        for (i,&v) in visits.iter().chain([83,0,u64::MAX].iter()).enumerate() {
            let mut e=Entry(exact_scene::Entry::new(v,1,0,i as u32,0,1,0,0));
            if i>=visits.len(){e.presented_stack=7;}
            put(v); put(e.order as u64 | (e.presented_stack as u64)<<32);
            for active in [true,false] {
                for linear in [false,true] {
                    let mut work=0;
                    let got=if linear {
                        e.select_linear(active.then_some(stack),||work+=1).unwrap()
                    } else {e.select_indexed_counted(active.then_some(&index),||work+=1)};
                    put(got.order as u64 | (got.0.stack().unwrap_or(0) as u64)<<32);
                    put(work);
                }
            }
        }
    }
}
