// Scene baseline: the same program over stock exact-core and over the K adapter.
// Workloads, fixed before measuring:
//   mount:  one turn creates 2,000 text nodes; the revision is taken, encoded and
//           acknowledged; a second turn removes them all and publishes again.
//   update: 2,000 published nodes; 500 turns each set the text of 8 nodes spread
//           across the slot range, then take, encode and acknowledge.
//   churn:  2,000 published nodes; 500 turns each remove 4 nodes and create 4,
//           then take, encode and acknowledge.
// Timing rule: one process runs each workload once to warm up, then 15 timed rounds;
// each round times every workload once. Raw nanoseconds per round are printed. A
// digest of every encoded revision must match between the builds.
use exact_core::{CoreSession, SlotId};
use std::{hint::black_box, time::Instant};

fn digest(h: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *h = (*h ^ u64::from(b)).wrapping_mul(0x100000001b3);
    }
}
fn publish(s: &mut CoreSession, h: &mut u64) {
    if let Some(r) = s.take_revision() {
        digest(h, &r.delta.encode().unwrap());
        s.acknowledge(r.epoch).unwrap();
    }
}
fn mounted(n: u32, h: &mut u64) -> (CoreSession, Vec<SlotId>) {
    let mut s = CoreSession::new(1);
    let ids = s
        .turn(|t| (0..n).map(|i| t.create_text(&format!("node {i}"))).collect::<Result<Vec<_>, _>>())
        .unwrap();
    publish(&mut s, h);
    (s, ids)
}
fn mount(h: &mut u64) {
    let (mut s, ids) = mounted(2000, h);
    s.turn(|t| ids.iter().try_for_each(|&id| t.remove(id))).unwrap();
    publish(&mut s, h);
    black_box(s);
}
fn update(h: &mut u64) {
    let (mut s, ids) = mounted(2000, h);
    for turn in 0..500u32 {
        s.turn(|t| {
            (0..8u32).try_for_each(|k| {
                let id = ids[((turn * 8 + k) * 997 % 2000) as usize];
                t.set_text(id, &format!("t{turn} k{k}"))
            })
        })
        .unwrap();
        publish(&mut s, h);
    }
}
fn churn(h: &mut u64) {
    let (mut s, mut ids) = mounted(2000, h);
    for turn in 0..500u32 {
        let gone: Vec<SlotId> = (0..4u32).map(|k| ids[((turn * 4 + k) * 613 % 2000) as usize]).collect();
        let fresh = s
            .turn(|t| {
                for &id in &gone {
                    t.remove(id)?;
                }
                (0..4u32).map(|k| t.create_text(&format!("c{turn} {k}"))).collect::<Result<Vec<_>, _>>()
            })
            .unwrap();
        for (k, id) in fresh.into_iter().enumerate() {
            ids[(((turn * 4 + k as u32) * 613) % 2000) as usize] = id;
        }
        publish(&mut s, h);
    }
}
fn main() {
    let work: [(&str, fn(&mut u64)); 3] = [("mount", mount), ("update", update), ("churn", churn)];
    let mut h = 0xcbf29ce484222325u64;
    for (_, f) in work {
        f(&mut h);
    }
    println!("digest {h:016x}");
    for round in 0..15 {
        for (name, f) in work {
            let mut d = 0xcbf29ce484222325u64;
            let t = Instant::now();
            f(&mut d);
            let ns = t.elapsed().as_nanos();
            println!("{round} {name} {ns} {d:016x}");
        }
    }
}
