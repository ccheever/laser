#![allow(dead_code)]
use exact_game_core::{components, Entity, Look, Owner, Tick};
use exact_game_store::Indexed;
use std::any::Any;
include!("original.rs");

#[derive(Clone, Copy, PartialEq)]
struct Shade(u64);
components! { looks: [Shade] }

#[derive(Clone, Default)]
struct Looks {
    rows: Indexed<RowKey, Row>,
    breaks: Vec<Entity>,
    scopes: Vec<[u64;4]>,
    turns: Vec<[u64;2]>,
}
fn key(i: u32) -> RowKey {
    (Owner::Entity(Entity { index: i, generation: 1 }), 17)
}
fn main() {
    for n in 0..12u64 {
        for x in [n,1+n%2,300+n,900+n] { eprintln!("{x}"); }
        let mut live = Looks::default();
        for i in 0..3 {
            live.rows.prepare();
            let slot = live.rows.prepare_insert(key(i));
            live.rows.publish_insert(slot, Row {
                value: boxed(Shade(n + i as u64)),
                born: 1 + i as u64,
                before: Some(boxed(Shade(n + 50 + i as u64))),
                changed: 4, scope: None,
            });
            live.rows.publish();
        }
        live.rows.prepare();
        let slot = live.rows.prepare_remove(&key(1)).unwrap();
        drop(live.rows.publish_remove(slot));
        live.rows.publish();
        live.breaks.push(Entity { index: n as u32, generation: 7 });
        live.scopes.extend([[n,0,300+n,0],[n+1,2,900+n,0],[n,7,0,0]]);
        live.turns.extend([[300+n,900+n],[300+n+1,900+n+1]]);
        let proof = live.clone();
        live.scopes.clear();
        live.turns.clear();
        let same = storage_same(&live, &proof);
        live.rows.clear();
        live.breaks.clear();
        println!("{}", u64::from(same));
        for i in [0,2] {
            let at = proof.rows.locate(&key(i)).unwrap();
            let row = proof.rows.at(at);
            println!("{at}");
            println!("{}", row.born);
            println!("{}", row.value.as_any().downcast_ref::<Shade>().unwrap().0);
            println!("{}", row.before.as_ref().unwrap().as_any().downcast_ref::<Shade>().unwrap().0);
        }
        for row in &proof.scopes {for x in row {println!("{x}");}}
        for turn in &proof.turns {for x in turn {println!("{x}");}}
        println!("{}", (u64::from(proof.breaks[0].generation)<<32) | u64::from(proof.breaks[0].index));
    }
}
