// Keyed baseline: the same program over stock exact-core and over the K adapter.
// Workloads, fixed before measuring:
//   receipts: a collection of 1,000 rows; 300 turns each apply a receipt of 8
//             edits (4 moves, 2 updates, a delete and an insert), then publish.
//   replace:  a collection of 500 string-keyed rows; 200 turns each reconcile a
//             complete snapshot that rotates the rows by 7, drops 3 and adds 3,
//             then publish.
//   order:    200 mount orders of a 2,000-node tree with a repeated interval.
//   forest:   200 groupings and walks of a 2,000-node region forest.
// (A first run timed order and forest together as one `schedule` workload.)
// Timing rule: one process runs each workload once to warm up, then 15 timed
// rounds; each round times every workload once. Raw nanoseconds per round are
// printed. A digest of every revision's bytes and every order must match
// between the builds.
use exact_core::{
    codec::{FieldDesc, TypeDesc, WireKind},
    keyed::{
        schedule::{schedule, Interval, Place, Topology},
        KeyedEdit, KeyedReceipt, RowBinding, RowSchema, Scalar,
    },
    layout_seam::{Constraints, LayoutKind},
    style_ir::StyleSite,
    CoreSession, SlotId,
};
use std::{hint::black_box, time::Instant};

const DESC: TypeDesc = TypeDesc {
    tag: 31,
    version: 1,
    fields: &[
        FieldDesc { id: 1, wire_kind: WireKind::Utf8, offset: 0, max_len: 64 },
        FieldDesc { id: 2, wire_kind: WireKind::Utf8, offset: 4, max_len: 2048 },
    ],
};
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
fn row(key: u32, text: &str) -> Vec<Scalar> {
    vec![Scalar::Utf8(format!("k{key}")), Scalar::Utf8(text.to_string())]
}
fn mounted(n: u32, h: &mut u64) -> (CoreSession, SlotId) {
    let mut s = CoreSession::new(19);
    s.set_layout_factory(Some(exact_core_layout::driver_all_without_inline));
    let p = s
        .turn(|t| {
            let p = t.layout_node("", None, LayoutKind::Container, Constraints::new(64000, 64000), StyleSite::default())?;
            t.mount_collection(p, RowSchema { desc: DESC, key_field: 0 }, RowBinding::text(1))?;
            Ok(p)
        })
        .expect("mount");
    s.turn(|t| t.replace_keyed(p, (0..n).map(|k| row(k, &format!("row {k}"))).collect()))
        .expect("rows");
    publish(&mut s, h);
    (s, p)
}
fn receipts(h: &mut u64) {
    let (mut s, p) = mounted(1000, h);
    let mut next = 1000;
    for turn in 0..300u32 {
        let c = s.collection(p).unwrap();
        let ids: Vec<SlotId> = c.iter().collect();
        let base = c.base();
        let pick = |k: u32| ids[((turn * 8 + k) * 613 % ids.len() as u32) as usize];
        let mut edits = Vec::new();
        for k in 0..4 {
            edits.push(KeyedEdit::Move { id: pick(k), dest_after_removal: (turn * 31 + k * 97) % 999 });
        }
        for k in 4..6 {
            let id = pick(k);
            let key = s.collection(p).unwrap().row(id).unwrap().fields()[0].clone();
            edits.push(KeyedEdit::Update { id, fields: vec![key, Scalar::Utf8(format!("t{turn} {k}"))] });
        }
        let gone = pick(6);
        edits.retain(|e| !matches!(e, KeyedEdit::Move { id, .. } | KeyedEdit::Update { id, .. } if *id == gone));
        edits.push(KeyedEdit::Delete(gone));
        edits.push(KeyedEdit::Insert { at: turn % 900, fields: row(next, "new") });
        next += 1;
        s.turn(|t| t.apply_keyed(KeyedReceipt { base, edits })).unwrap();
        publish(&mut s, h);
    }
}
fn replace(h: &mut u64) {
    let (mut s, p) = mounted(500, h);
    let mut keys: Vec<u32> = (0..500).collect();
    let mut next = 500;
    for turn in 0..200u32 {
        keys.rotate_left(7);
        for k in 0..3 {
            let at = ((turn * 3 + k) * 211 % keys.len() as u32) as usize;
            keys.remove(at);
        }
        for k in 0..3 {
            let at = ((turn * 5 + k) * 127 % keys.len() as u32) as usize;
            keys.insert(at, next);
            next += 1;
        }
        let rows = keys.iter().map(|&k| row(k, &format!("row {k}"))).collect();
        s.turn(|t| t.replace_keyed(p, rows)).unwrap();
        publish(&mut s, h);
    }
}
fn tree() -> (Vec<(u32, Option<u32>, u32)>, Vec<Place>, Vec<Place>) {
    // Node i's parent is (i-1)/4, its order i%4 + i/64; every ninth node past
    // the first nine is an arm root; region r sits under node 9r.
    let nodes: Vec<(u32, Option<u32>, u32)> =
        (0..2000u32).map(|i| (i, (i > 0).then(|| (i - 1) / 4), i % 4 + i / 64)).collect();
    let places: Vec<Place> = nodes
        .iter()
        .map(|&(i, parent, order)| Place {
            arm: (i % 9 == 8 && i > 8).then_some(i / 9),
            parent: parent.filter(|_| i % 9 != 8 || i <= 8),
            order,
        })
        .collect();
    let regions: Vec<Place> = (0..200u32).map(|r| Place { arm: None, parent: Some(r * 9), order: r % 5 }).collect();
    (nodes, places, regions)
}
fn span(round: u32) -> Option<Interval<u32>> {
    Interval::new([(Some(0u32), 1 + round % 2), (Some(0), 2)].into_iter())
}
fn orders(h: &mut u64) {
    let (nodes, _, _) = tree();
    for round in 0..200u32 {
        let (order, marker) = schedule(nodes.iter().copied(), span(round));
        digest(h, &(order.len() as u64).to_le_bytes());
        digest(h, &(marker.map_or(0, |m| m.1) as u64).to_le_bytes());
        for id in order.iter().step_by(97) {
            digest(h, &id.to_le_bytes());
        }
    }
}
fn forests(h: &mut u64) {
    let (_, places, regions) = tree();
    for round in 0..200u32 {
        let tree = Topology::with_uses(span(round).unwrap(), &places, &regions, &[], &[], &[]).unwrap();
        let found = tree.descendants(|r| r * 2..r * 2 + 2).unwrap();
        digest(h, &(found.len() as u64).to_le_bytes());
        for id in found.iter().step_by(97) {
            digest(h, &id.to_le_bytes());
        }
    }
}
fn main() {
    let workloads: [(&str, fn(&mut u64)); 4] =
        [("receipts", receipts), ("replace", replace), ("order", orders), ("forest", forests)];
    let mut h = 0xcbf29ce484222325u64;
    for (_, w) in &workloads {
        w(&mut h);
    }
    println!("digest {h:016x}");
    for round in 0..15 {
        let mut line = format!("round {round}");
        for (name, w) in &workloads {
            let mut d = 0xcbf29ce484222325u64;
            let t = Instant::now();
            w(&mut d);
            let ns = t.elapsed().as_nanos();
            black_box(d);
            line += &format!(" {name} {ns}");
        }
        println!("{line}");
    }
}
