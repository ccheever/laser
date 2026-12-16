#![allow(dead_code, unused_imports)]
include!("listing_picture.rs");
use authoring::{Authored, Listing, Node};
#[derive(Clone,Copy,Data)]
struct Palette { index:u32 }
authored! { Tables { params: [], tables: [Palette], looks: [] } }
struct Scene;
impl Game for Scene {
    type Args=u32;
    fn registration()->Registration { Registration::new().list(list()) }
    fn setup(_: &mut World,_:&u32) {}
    fn tick(_: &mut World,_:&Input,_:&u32) {}
}
struct Bundle;
impl Authored for Bundle {
    fn list(to:&mut impl Listing) {
        to.params::<Body>(||panic!("a description cannot run a probe"));
        Tables::list(to);
        Listed::list(to);
    }
}
struct Duplicate;
impl Authored for Duplicate {
    fn list(to:&mut impl Listing) {
        Bundle::list(to);
        Bundle::list(to);
    }
}
struct Invalid;
impl Authored for Invalid {
    fn list(to:&mut impl Listing) {
        Duplicate::list(to);
        to.params::<u32>(||0);
    }
}
fn send(bytes:&[u8]) {
    eprintln!("{}",bytes.len());
    for block in bytes.chunks(8) {
        let mut word=[0u8;8];
        word[..block.len()].copy_from_slice(block);
        eprintln!("{}",u64::from_le_bytes(word));
    }
}
fn item<T:data::Data>() {
    let mut w=data::Writer::new();
    T::shape().encode(&mut w);
    send(w.as_bytes());
    send(std::any::type_name::<T>().as_bytes());
}
fn text(s:&str) {
    println!("{}\n{}",s.len(),data::fnv1a(s.as_bytes()));
}
fn main() {
    item::<Body>();
    item::<Palette>();
    item::<Style>();
    item::<u32>();
    eprintln!("{}",KEYS.len());
    for name in KEYS {send(name.as_bytes());}
    let d=authoring::describe::<Scene,Bundle>().unwrap();
    println!("{}",d.tools.len()-2);
    for t in d.tools.iter().skip(2) {
        let Node::Record(id,..)=d.nodes[t.node as usize] else {panic!()};
        println!("{}\n{id}", t.role as u32);
        text(&t.path);
    }
    text(&authoring::describe::<Scene,Duplicate>().unwrap_err());
    text(&authoring::describe::<Scene,Invalid>().unwrap_err());
}
