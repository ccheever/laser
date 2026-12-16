#![allow(dead_code, unused_imports)]
use exact_game_core::{Game, Data};
use exact_game_core::data::Writer;

fn observe<G: Game>() {
    let reg = G::registration();
    let mut words = [0u64; 32];
    words[0] = u64::from(reg.tick_rate());
    words[1] = reg.lists().len() as u64;
    for (i, list) in reg.lists().iter().enumerate() {
        let start = 2 + i * 4;
        words[start] = list.id.0;
        words[start+1] = list.columns.len() as u64;
        words[start+2] = list.looks.len() as u64;
        words[start+3] = list.resources.len() as u64;
    }
    let mut w = Writer::new();
    G::Args::shape().encode(&mut w);
    words[10] = w.as_bytes().len() as u64;
    for (i, b) in w.as_bytes().iter().enumerate() {
        words[11+i] = u64::from(*b);
    }
    for word in words {
        println!("{word}");
    }
}
mod scene {
    include!("scene.rs");
    pub fn check() { super::observe::<Scene>(); }
}
mod field {
    include!("field.rs");
    pub fn check() { super::observe::<Field>(); }
}
mod ordinary {
    include!("ordinary.rs");
    pub fn check() { super::observe::<Ordinary>(); }
}
mod scratch {
    include!("scratch.rs");
    pub fn check() { super::observe::<Example>(); }
}
fn main() {
    scene::check();
    field::check();
    ordinary::check();
    scratch::check();
}
