// Isolation baseline: the same program over stock exact-core and over the K adapter.
// Workloads, fixed before measuring:
//   churn:  one sandboxed and one first-party arena; 2,000 sub-arena turns, each
//           in the sandboxed arena creating 4 texts, setting the text of 4 live
//           ones and removing the 4 oldest (once 64 are live); each turn is
//           published, acknowledged and the ack advanced.
//   refuse: 2,000 turns in the sandboxed arena that create 2 texts and set one
//           past the byte quota, refused and rolled back.
//   poison: 3,000 widgets, each begun, begun again (quarantined), then 1 in 3
//           blessed before a third attempt and 1 in 5 quarantined at once; the
//           table passes its 1,024-entry bound.
// Timing rule: one process runs each workload once to warm up, then 15 timed
// rounds; each round times every workload once. Raw nanoseconds per round are
// printed. A digest of every encoded revision, slot count and verdict must
// match between the builds.
use exact_core::{
    sub_arena::{SubArenaId, SubArenaProfile, SubArenaQuota, SubArenaTable},
    CoreSession, SlotId,
};
use std::{collections::VecDeque, hint::black_box, time::Instant};

fn digest(h: &mut u64, word: u64) {
    *h = (*h ^ word).wrapping_mul(0x100000001b3);
}
fn publish(s: &mut CoreSession, table: &mut SubArenaTable, h: &mut u64) {
    if let Some(r) = s.take_revision() {
        for b in r.delta.encode().unwrap() {
            digest(h, u64::from(b));
        }
        s.acknowledge(r.epoch).unwrap();
        table.advance_ack(r.epoch);
    }
}
const SB: SubArenaId = SubArenaId(1);
const FP: SubArenaId = SubArenaId(2);
fn arenas() -> (CoreSession, SubArenaTable) {
    let s = CoreSession::new(3);
    let mut table = SubArenaTable::default();
    table.register(SB, SubArenaProfile::Sandboxed, SubArenaQuota::SANDBOXED_DEFAULT).unwrap();
    table.register(FP, SubArenaProfile::FirstParty, SubArenaQuota::FIRST_PARTY_DEFAULT).unwrap();
    (s, table)
}
fn churn(h: &mut u64) {
    let (mut s, mut table) = arenas();
    let mut live: VecDeque<SlotId> = VecDeque::new();
    for turn in 0..2000u32 {
        let old: Vec<SlotId> = if live.len() >= 64 { live.drain(..4).collect() } else { Vec::new() };
        let touch: Vec<SlotId> = live.iter().step_by(9).take(4).copied().collect();
        let made = table
            .run_turn(&mut s, SB, SubArenaProfile::Sandboxed, |t| {
                let made = (0..4).map(|k| t.create_text(&format!("w{turn}.{k}"))).collect::<Result<Vec<_>, _>>()?;
                for &id in &touch {
                    t.set_text(id, &format!("u{turn}"))?;
                }
                for &id in &old {
                    t.remove(id)?;
                }
                Ok(made)
            })
            .unwrap();
        live.extend(made);
        publish(&mut s, &mut table, h);
        digest(h, u64::from(table.live_slots(SB)) << 32 | table.bytes_used(SB) as u64);
        digest(h, u64::from(table.aggregate_sandboxed_slots()));
    }
}
fn refuse(h: &mut u64) {
    let (mut s, mut table) = arenas();
    let big = "x".repeat(300_000);
    for turn in 0..2000u32 {
        let r = table.run_turn(&mut s, SB, SubArenaProfile::Sandboxed, |t| {
            let a = t.create_text("a")?;
            t.create_text("b")?;
            t.set_text(a, if turn % 2 == 0 { &big } else { "fits" })
        });
        digest(h, u64::from(r.is_ok()));
        digest(h, u64::from(table.live_slots(SB)) << 32 | table.bytes_used(SB) as u64);
        publish(&mut s, &mut table, h);
    }
}
fn poison(h: &mut u64) {
    let (_, mut table) = arenas();
    for id in 0..3000u64 {
        let hash = id.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        digest(h, u64::from(table.begin_widget_attempt(id, hash).is_ok()));
        if id % 3 == 0 {
            table.bless_widget(id, hash);
        }
        digest(h, u64::from(table.begin_widget_attempt(id, hash).is_ok()));
        if id % 5 == 0 {
            table.quarantine_widget(id, hash);
        }
        digest(h, u64::from(table.begin_widget_attempt(id, hash).is_ok()));
        digest(h, u64::from(table.is_quarantined(id / 2, (id / 2).wrapping_mul(0x9e37_79b9_7f4a_7c15))));
    }
}
fn main() {
    let work: [(&str, fn(&mut u64)); 3] = [("churn", churn), ("refuse", refuse), ("poison", poison)];
    let mut h = 0xcbf29ce484222325u64;
    for (_, f) in work {
        f(&mut h);
    }
    println!("digest {h:016x}");
    for round in 0..15 {
        print!("round {round}");
        for (name, f) in work {
            let mut d = 0xcbf29ce484222325u64;
            let t = Instant::now();
            f(&mut d);
            print!(" {name} {}", t.elapsed().as_nanos());
            black_box(d);
        }
        println!();
    }
}
