#![allow(dead_code, unused_imports)]
use exact_game_core::data::{Shape, About, Form, Writer};
use exact_game_core::*;
use std::cell::Cell;
mod table {
    include!("table.rs");
    pub fn exercise() {
        super::bind::<Table>(list(),0,1,0);
    }
}
mod supplied {
    include!("resource_blob.rs");
    pub fn exercise() {
        super::bind::<Blob>(list(),0,2,1);
        super::bind::<Seen>(list(),1,3,2);
    }
}
mod ordinary {
    include!("other_blob.rs");
    pub fn exercise() {
        super::bind::<Blob>(list(),0,4,3);
    }
}
include!("ledger.rs");
fn bind<R: Resource>(list:&List, local:usize, body:u64, slot:u64) {
    let entry=&list.resources[local];
    assert_eq!(list.id,R::LIST);
    assert_eq!(local,R::INDEX as usize);
    assert_eq!(entry.id,R::ID);
    for word in [list.id.0,local as u64,entry.id,body] { eprintln!("{word}"); }
    for word in [R::LIST.0,R::INDEX as u64,entry.id,body,slot,list.resources.len() as u64,
                 std::mem::needs_drop::<R>() as u64,(body==5) as u64] {println!("{word}");}
    exercise(entry,body);
}
fn exercise(entry: &exact_game_core::ResourceEntry, _kind: u64) {
    let shape = (entry.shape)();
    let mut w = Writer::new();
    shape.encode(&mut w);
    let Shape::Record(root) = shape else { panic!() };
    let About::Record(name, fields) = (entry.about)() else { panic!() };
    let form = match fields.form { Form::Named => 0, Form::Positional => 1, Form::Unit => 2 };
    let field = &root.fields[0];
    let told = &fields.fields[0];
    let child = match (told.about)() {
        About::Plain => 0,
        About::Items(item) => { assert!(matches!(item(), About::Plain)); 3 },
        _ => panic!(),
    };
    let mut out = vec![root.id, hash(root.name), hash(field.name), u64::from(field.tag),
                       root.fields.len() as u64, root.retired.0.len() as u64,
                       field.default.is_some() as u64, w.as_bytes().len() as u64];
    for i in 0..19 {
        out.push(u64::from(w.as_bytes().get(i).copied().unwrap_or_default()));
    }
    out.extend([4,hash(name),form,fields.fields.len() as u64,child,hash(told.unit),
                told.default.is_some() as u64,entry.id,hash(entry.short),hash(entry.name)]);
    for value in out { println!("{value}"); }
}
fn hash(name: &str) -> u64 {
    name.bytes().fold(0u64,|n,b|n.wrapping_mul(257).wrapping_add(u64::from(b)))
}
fn main(){
    table::exercise();
    supplied::exercise();
    ordinary::exercise();
    bind::<kept::Ledger>(kept::list(),0,5,4);
}
