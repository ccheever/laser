#![allow(dead_code)]
use exact_game_core::{Data, data};
use std::{marker::PhantomData, rc::Rc};
mod looks { include!("projection_trait.rs"); }
include!("projection_rows.rs");
use looks::Projection;

// The test supplies only committed values at the slots read by publish.
pub struct Looks(Vec<Published>);
impl Looks {
    fn projected_value(&self, slot: usize) -> &dyn std::any::Any { &self.0[slot] }
}

const KEYS: [&str; 3] = ["z", "aa", "a"];
fn key(name: &str) -> u64 { KEYS.iter().position(|k| *k == name).unwrap() as u64 }
fn value(v: &Publish) -> u64 { u64::from_le_bytes(v.bytes().try_into().unwrap()) }
fn sample(name: usize, n: u64) -> Published {
    Published(Publish::new(Publication::named(KEYS[name]), &n))
}
fn main() {
    // Each slot has a different old value until after recording.
    let mut store = Looks(vec![sample(0, 0), sample(0, 0), sample(0, 0)]);
    let actions: &[&[(usize, usize, u64)]] = &[
        &[(2,0,10), (1,1,11), (0,2,12)],
        &[(1,1,31), (3,0,0)],
        &[(3,0,0), (3,2,0), (2,0,10)],
        &[],
        &[(3,0,0), (3,1,0)],
        &[(1,1,90), (0,2,21)],
        &[(3,2,0), (0,2,21), (1,1,99)],
        &[],
        &[],
    ];
    let mut projection: Box<dyn Projection> = Box::<Rows>::default();
    for (frame, edits) in actions.iter().enumerate() {
        let serial = frame as u64 + 1;
        projection.begin(serial);
        projection.prepare();
        eprintln!("{}",edits.len());
        for &(slot, name, n) in *edits {
            let removed = sample(name, 0);
            let gone = (slot == 3).then_some(&removed as &dyn std::any::Any);
            projection.record(slot, gone);
            for word in [slot as u64, name as u64, n] { eprintln!("{word}"); }
        }
        let mut candidate = projection.copy();
        candidate.reserve();
        for &(slot, name, n) in *edits {
            if slot != 3 { store.0[slot] = sample(name, n); }
        }
        candidate.publish(&store, serial);
        assert_eq!(projection.any().downcast_ref::<Rows>().unwrap().pending.len(), edits.len());
        let rows = candidate.any().downcast_ref::<Rows>().unwrap();
        let mut words = vec![serial, rows.pending.len() as u64, rows.values.len() as u64,
                             rows.log.len() as u64];
        for name in KEYS {
            words.push(rows.names.get(name).map_or(u32::MAX as u64, |i| i as u64));
        }
        for v in &rows.values { words.extend([key(v.name()), value(v), v.born()]); }
        for (when, change) in &rows.log {
            words.extend([*when, key(change.name()), u64::from(change.value().is_some()),
                          change.value().map_or(0, value), change.value().map_or(0, Publish::born)]);
        }
        for word in words { println!("{word}"); }
        projection = candidate;
    }
}
