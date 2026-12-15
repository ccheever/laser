// Session baseline: the same program over stock exact-core and over the K adapter.
// Workloads, fixed before measuring:
//   turns: 20,000 turns that each set the text of one of 64 nodes; every 100th
//          turn the revision is taken, encoded and acknowledged.
//   seek:  a window over 100,000 rows; 1,000 seeks of a 40-row range that moves
//          by 7 rows (33 kept, 7 depart, 7 arrive), each queued in one turn and
//          applied in a document, then published.
//   jump:  1,000 seeks alternating between rows 0..40 and 50,000..50,040 (all
//          depart, all arrive), each published.
// Timing rule: one process runs each workload once to warm up, then 15 timed
// rounds; each round times every workload once. Raw nanoseconds per round are
// printed. A digest of every encoded revision must match between the builds.
use exact_core::{
    layout_seam::{Constraints, LayoutKind},
    window::WindowRequest::Seek,
    CoreFault, CoreSession, SlotId,
};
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
fn turns(h: &mut u64) {
    let mut s = CoreSession::new(1);
    let ids = s
        .turn(|t| (0..64).map(|i| t.create_text(&format!("n{i}"))).collect::<Result<Vec<_>, _>>())
        .unwrap();
    publish(&mut s, h);
    for turn in 0..20_000u32 {
        let id = ids[(turn * 37 % 64) as usize];
        s.turn(|t| t.set_text(id, if turn % 2 == 0 { "even" } else { "odd" })).unwrap();
        if turn % 100 == 99 {
            publish(&mut s, h);
        }
    }
    black_box(s);
}
fn render(i: u32) -> Result<(LayoutKind, String), CoreFault> {
    Ok((LayoutKind::Text, format!("row {i}")))
}
fn window(h: &mut u64) -> (CoreSession, SlotId) {
    let mut s = CoreSession::new(2);
    s.set_layout_factory(Some(exact_core_layout::driver_all_without_inline));
    let root = s
        .turn(|t| {
            let root = t.layout_node("root", None, LayoutKind::Container, Constraints::new(6400, 6400), Default::default())?;
            t.mount_window(root, 100_000)?;
            Ok(root)
        })
        .unwrap();
    publish(&mut s, h);
    (s, root)
}
fn seek_to(s: &mut CoreSession, root: SlotId, range: core::ops::Range<u32>, h: &mut u64) {
    s.turn(|t| {
        t.queue_window(root, Seek, range)?;
        t.into_view(|q| q.document(root, |d| d.apply_window(Seek, render)))
    })
    .unwrap();
    publish(s, h);
}
fn seek(h: &mut u64) {
    let (mut s, root) = window(h);
    for k in 0..1000u32 {
        seek_to(&mut s, root, k * 7..k * 7 + 40, h);
    }
}
fn jump(h: &mut u64) {
    let (mut s, root) = window(h);
    for k in 0..1000u32 {
        let start = if k % 2 == 0 { 0 } else { 50_000 };
        seek_to(&mut s, root, start..start + 40, h);
    }
}
fn main() {
    let work: [(&str, fn(&mut u64)); 3] = [("turns", turns), ("seek", seek), ("jump", jump)];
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
