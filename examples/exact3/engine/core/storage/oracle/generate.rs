//! Public APIs use the original exact-core rlib. The unmodified private
//! modules are compiled at their original paths in a separate test crate.
#![allow(dead_code, unused_imports)]
extern crate alloc;
use exact_core::{ordered::Ordered, CoreFault};
use std::io::Write;
include!(env!("CORE_PRIVATE_MODULES"));
mod codec_vectors;

// Only Pages is used from slot.rs. The compiled but unreachable slot
// allocator references a journal. Make a journal impossible to construct.
mod journal {
    use super::*;
    pub enum Undo {
        MetaPage(u32),
    }
    pub enum TxnJournal {}
    pub struct DedupStamp(pub u64);
    impl TxnJournal {
        pub fn reserve_one(&mut self) -> Result<(), CoreFault> {
            match *self {}
        }
        pub fn record(&mut self, _: Undo) {
            match *self {}
        }
        pub fn before_meta(&mut self, _: u32, _: slot::Meta) -> Result<(), CoreFault> {
            match *self {}
        }
        pub fn before_heads(&mut self, _: slot::Heads) -> Result<(), CoreFault> {
            match *self {}
        }
    }
}
mod stepped {
    thread_local! {
        pub static STEPS: std::cell::RefCell<Vec<u64>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    pub fn observe(value: u64) {
        STEPS.with(|log| log.borrow_mut().push(value));
    }
    pub async fn yield_checkpoint() {
        observe(u64::MAX);
        std::future::ready(()).await
    }
}

fn save(name: &str, data: &[u8]) {
    std::fs::write(format!("{name}.bin"), data).unwrap();
    println!("{name} {}", data.len());
}
fn word(out: &mut Vec<u8>, v: u64) {
    out.extend(v.to_le_bytes());
}
fn pairs(out: &mut Vec<u8>, iter: impl Iterator<Item = (u64, u64)>) {
    let list = iter.collect::<Vec<_>>();
    word(out, list.len() as u64);
    for (k, v) in list {
        word(out, k);
        word(out, v);
    }
}
fn pool(n: u32, name: &str) {
    let p = shared::Pool::default();
    let mut held = Vec::new();
    let mut b = Vec::new();
    let first = p.put(0u64).unwrap();
    p.refuse_page();
    while let Ok(h) = p.put(p.allocated_slots() as u64) {
        held.push(h);
    }
    let boundary = p.allocated_slots();
    assert_eq!(boundary, 16);
    word(&mut b, boundary as u64);
    word(&mut b, n as u64);
    for i in boundary..n {
        held.push(p.put(i as u64).unwrap());
    }
    if n == slot::SLOT_LIMIT {
        assert!(matches!(p.put(0), Err(CoreFault::AllocationRefused)))
    }
    for v in &held {
        word(&mut b, *v.get());
    }
    assert!(first.clone().take_sole().is_none());
    word(&mut b, first.take_sole().unwrap());
    let reused = p.put(7).unwrap();
    if n == slot::SLOT_LIMIT {
        assert!(matches!(p.put(8), Err(CoreFault::AllocationRefused)))
    }
    word(&mut b, reused.take_sole().unwrap());
    drop(held);
    word(&mut b, p.reclaims());
    p.give_back();
    word(&mut b, p.allocated_slots() as u64);
    save(name, &b);
}
fn retention() {
    let mut b = Vec::new();
    for n in [2730, 2731] {
        let p = shared::Pool::default();
        let held = (0..n)
            .map(|key| p.put(key as u64).unwrap())
            .collect::<Vec<_>>();
        word(&mut b, n);
        p.give_back();
        word(&mut b, p.allocated_slots() as u64);
        drop(held);
        p.give_back();
        word(&mut b, p.allocated_slots() as u64);
        word(&mut b, p.reclaims());
    }
    save("retention", &b);
}

fn release(d: directory::Directory<u64>, b: &mut Vec<u8>) {
    use std::{
        future::Future,
        pin::pin,
        task::{Context, Waker},
    };
    let mut op = pin!(d.drop_with_async(async |v| stepped::observe(v)));
    let mut context = Context::from_waker(Waker::noop());
    assert!(op.as_mut().poll(&mut context).is_ready());
    stepped::STEPS.with(|s| {
        let mut steps = s.borrow_mut();
        word(b, steps.len() as u64);
        for value in steps.drain(..) {
            word(b, value);
        }
    });
}
fn dir(n: u64, name: &str) {
    let mut d = directory::Directory::default();
    let mut b = Vec::new();
    word(&mut b, n);
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    for i in 0..n {
        x = x
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let k = if i % 3 == 0 { i } else { x };
        d.put(k, i);
        word(&mut b, k);
    }
    let snap = d.clone();
    let keys = snap.iter().map(|(k, _)| k).collect::<Vec<_>>();
    for (i, k) in keys.into_iter().enumerate() {
        word(&mut b, k);
        word(&mut b, *d.get(k).unwrap());
        if i % 2 == 0 {
            *d.get_mut(k).unwrap() += 10000;
        } else {
            d.remove(k);
        }
    }
    d.remove(u64::MAX);
    assert!(d.get_mut(u64::MAX).is_none());
    pairs(&mut b, snap.iter().map(|(k, &v)| (k, v)));
    pairs(&mut b, d.iter().map(|(k, &v)| (k, v)));
    release(snap, &mut b);
    release(d, &mut b);
    save(name, &b);
}
fn ordered(n: u64, name: &str) {
    let mut map = Ordered::default();
    let mut seed = 7u64;
    let mut snaps = Vec::new();
    let mut b = vec![];
    word(&mut b, n);
    for step in 0..n {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let key = (seed >> 33) % 512;
        let add = seed >> 63 == 0;
        let changed = if add {
            map.insert(key, step)
        } else {
            map.remove(&key)
        };
        if step % 400 == 0 {
            snaps.push(map.clone());
        }
        word(
            &mut b,
            key | ((add as u64) << 16) | ((changed as u64) << 17) | ((map.len() as u64) << 32),
        );
    }
    snaps.push(map);
    word(&mut b, snaps.len() as u64);
    for snap in snaps {
        pairs(&mut b, snap.iter().map(|(&k, &v)| (k, v)));
        for from in [0, 100, 511, 600, snap.iter().next().map_or(0, |(k, _)| *k)] {
            word(&mut b, from);
            pairs(&mut b, snap.range_from(&from).map(|(&k, &v)| (k, v)));
        }
    }
    save(name, &b);
}
fn cost(large: bool, name: &str) {
    let mut b = vec![];
    for seed in [false, true] {
        for n in if large { [1000, 16000] } else { [32, 127] } {
            let mut before = Ordered::default();
            for key in 0..n {
                before.insert(key * 2u64, ());
            }
            let mut after = if seed {
                let mut m = Ordered::default();
                for (&k, _) in before.iter() {
                    m.insert(k, ());
                }
                m
            } else {
                before.clone()
            };
            after.insert(n + 1, ());
            after.remove(&(n / 2 * 2));
            word(&mut b, n);
            word(&mut b, seed as u64);
            word(&mut b, after.copied_from(&before) as u64);
        }
    }
    save(name, &b);
}
fn main() {
    pool(256, "pool");
    retention();
    pool(slot::SLOT_LIMIT, "full_pool");
    dir(96, "short_directory");
    dir(2000, "directory");
    ordered(200, "short_ordered");
    ordered(4000, "ordered");
    cost(false, "cost");
    cost(true, "full_cost");
    codec_vectors::generate();
}
