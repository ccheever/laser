#![allow(dead_code, unused_imports)]
use exact_game_core::data::{Shape, About, Form, Writer};
mod table {
    include!("table.rs");
    pub fn exercise() {
        super::exercise(&list().resources[0], 1);
    }
}
mod supplied {
    include!("resource_blob.rs");
    pub fn exercise() {
        let list = list();
        super::exercise(&list.resources[0], 2);
        super::exercise(&list.resources[1], 3);
    }
}
fn exercise(entry: &exact_game_core::ResourceEntry, kind: u64) {
    eprintln!("{kind}");
    eprintln!("{}",entry.id);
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
fn main() {
    table::exercise();
    supplied::exercise();
}
