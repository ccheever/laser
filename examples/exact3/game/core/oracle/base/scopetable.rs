#![allow(dead_code)]
use std::mem::size_of;
mod declarations {
    use crate::exact_game_store;
    type RowKey = (exact_game_core::Owner, u64);
    include!("scopetable_def.rs");
}
#[path="scopetable_store.rs"]
mod exact_game_store;
use declarations::{Dependency, Scope, ScopeTable};

fn main() {
    for v in [size_of::<Option<Scope>>(),size_of::<(exact_game_core::Owner,u64)>(),size_of::<Dependency>()] { eprintln!("{v}"); }
    let mut t = ScopeTable::default();
    let mut world = None;
    let mut ops = Vec::new();
    for high in [8_000,64_000,u32::MAX-1] {
        ops.extend([(0,0,0),(1,high,1),(1,0,512),(2,high,1),(4,high,0)]);
    }
    ops.extend([(1,u32::MAX,1),(2,u32::MAX,1),(3,u32::MAX,1),(4,u32::MAX,0)]);
    for index in [512,1024,1536,1<<17,1<<25,1<<26,1<<27] { ops.push((1,index,1)); }
    ops.push((5,0,15));
    for index in [512,1024,1536,1<<17,1<<25,1<<26,1<<27] { ops.push((3,index,1)); }
    ops.extend([(1,1024,1),(6,0,4),(1,1<<27,1),(3,1024,1),(6,0,1),(6,0,0),(4,512,0)]);
    for n in [8192,65536] {
        ops.extend([(0,0,0),(2,0,n),(5,0,n/8),(3,n/8,n-n/8),(6,0,n/4096),
                    (4,n-1,0),(3,0,n/8),(6,0,0),(2,n-1,1),(4,0,0)]);
    }
    for (op,key,n) in ops {
        for v in [op,key,n] { eprintln!("{v}"); }
        let mut budget = 0;
        match op {
            0 => {t=ScopeTable::default(); world=None;},
            1..=3 => for i in 0..n {
                let key=key+i;
                let entry=if key==u32::MAX {&mut world} else { t.entry(key) };
                let old=entry.is_some();
                if op==3 { assert!(old); *entry=None; }
                else {
                    let s=entry.get_or_insert_with(Scope::default);
                    s.stage=(key ^ 345) as usize;
                    s.epoch=u64::from(key)*7+5;
                    if op==2 {
                        s.reads.first=1u64<<(key%64);
                        s.reads.other.push(Dependency::Tick);
                        s.reads.own.push(21);
                        s.rows.push((exact_game_core::Owner::Entity(exact_game_core::Entity{index:key,generation:5}),32));
                    }
                }
                if key!=u32::MAX { t.resize(key,!old,op==3); }
            },
            4=>{},
            5=>t.reserve_removals(n as usize),
            6=>budget=t.compact(n as usize),
            _=>unreachable!(),
        }
        let mut bytes=t.retained_bytes();
        let mut hash=0u64;
        let mut live=0;
        for &page in &t.pages {
            hash=hash.wrapping_mul(65599).wrapping_add(1+u64::from(page));
            for i in 0..512 {
                if let Some(s)=t.get(page*512+i) {
                    live+=1;
                    bytes+=s.rows.capacity()*size_of::<(exact_game_core::Owner,u64)>()+s.reads.own.capacity()*8+s.reads.other.capacity()*size_of::<Dependency>();
                }
            }
        }
        let s=if key==u32::MAX {world.as_ref()} else {t.get(key)};
        for v in [budget as u64,t.pages.len() as u64,hash,live,bytes as u64,s.map_or(0,|s| s.stage as u64),
                  s.map_or(0,|s|s.epoch),s.map_or(0,|s|s.reads.first),s.map_or(0,|s|s.rows.len() as u64)] {
            println!("{v}");
        }
    }
}
