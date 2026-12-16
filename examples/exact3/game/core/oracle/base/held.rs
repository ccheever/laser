#![allow(dead_code, private_interfaces)]
use exact_game_core::{authored, Data, data::{self, fnv1a, DecodeError, Named}};
use std::{any::Any, rc::Rc};
mod authoring {
    pub use exact_game_core::authoring::LookRow;
    pub use crate::look_read::LookBake;
}
use authoring::{LookBake, LookRow};
mod present { pub mod scopes {
    pub fn missing(_: &'static str, _: String) -> ! { panic!("missing") }
    pub fn look_part(row:u64,key:u64) -> (u64,u64) { (row,key) }
} }
use present::scopes as no;
mod content { pub fn raise(_: (u64,u64)) -> ! { panic!("collision") } }
mod look_read {
    use super::{LookRow,data};
    include!("held_read.rs");
}
struct Scopes {
    look_rows: Option<Rc<LookRows>>, bake: Option<LookBake>, look_changed: Vec<(u64,u64)>,
}
struct Sim { scopes: Scopes }
include!("held_rows.rs");
include!("held_style.rs");

fn push(h: &mut u64, n: u64) { *h=h.wrapping_mul(257).wrapping_add(n); }
fn hash(bytes: &[u8]) -> u64 {
    let mut h=0;
    for b in bytes { push(&mut h,u64::from(*b)); }
    h
}
fn main() {
    const ROW:u64 = fnv1a(Style::NAME.as_bytes());
    let mut bake = [(ROW,fnv1a(b"global"),&[0,0,0,0][..]),(ROW,fnv1a(b"r1"),&[7,0,0,0][..])];
    bake.sort_by_key(|r| (r.0,r.1));
    let bake=LookBake::new(1,Box::leak(Box::new(bake)));
    let mut sim=Sim{scopes:Scopes{look_rows:None,bake:Some(bake),look_changed:vec![]}};
    eprintln!("{ROW}");
    for (n,changed) in [(1,false),(8,false),(8,true),(64,false),(64,true),(64,true),(8,true),(0,false)] {
        let mut rows = LookRows::default();
        let mut requests = Vec::new();
        for i in (0..n).rev() {
            let value=if i==0 {0} else {i as u32};
            requests.push((KEYS[i],value));
        }
        if changed { requests.push((KEYS[n/2], u32::MAX)); }
        eprintln!("{}",requests.len());
        for (key,value) in requests {
            eprintln!("{}",key.len());
            for b in key.bytes() { eprintln!("{b}"); }
            eprintln!("{value}");
            rows.set(key,Style{value});
        }
        let rows=Rc::new(rows);
        let old=sim.scopes.look_rows.clone();
        sim.scopes.look_changed.clear();
        sim.lend_look_rows(rows.clone());
        let mut hash_rows=0;
        let mut values=0;
        for (row,key,_,bytes,spelling) in &rows.0 {
            push(&mut hash_rows,*row);
            push(&mut hash_rows,*key);
            push(&mut hash_rows,hash(spelling.as_bytes()));
            push(&mut hash_rows,u32::from_le_bytes(bytes.as_slice().try_into().unwrap()) as u64);
            let value=LookRows::get::<Style>(Some(&rows),Some(bake),spelling);
            push(&mut values,u64::from(value.value));
        }
        let mut changes=0;
        for &(row,key) in &sim.scopes.look_changed {
            push(&mut changes,row);
            push(&mut changes,key);
        }
        let (searches,decodes)=rows.work();
        for v in [rows.0.len() as u64,hash_rows,values,searches,decodes,
                  sim.scopes.look_changed.len() as u64,changes,old.as_ref().map_or(0,|r|r.0.len() as u64)] {
            println!("{v}");
        }
    }
}
