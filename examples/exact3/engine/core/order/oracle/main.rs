#![allow(dead_code)]
extern crate alloc;
use exact_core::{CoreFault, SlotId};
mod stepped {
    pub async fn yield_checkpoint() {
        let mut yielded = false;
        std::future::poll_fn(move |_| {
            if std::mem::replace(&mut yielded, true) {
                std::task::Poll::Ready(())
            } else {
                std::task::Poll::Pending
            }
        })
        .await
    }
}
mod splices;
use splices::{
    coalesce_splices, ChildOrder, PendingSplices, SceneBase, SpliceEdit, SpliceEdit::*, TurnSplices,
};
const PARENT: SlotId = SlotId {
    slot: 17,
    generation: 41,
};
fn id(n: u32) -> SlotId {
    SlotId {
        slot: n,
        generation: n.wrapping_mul(65537),
    }
}
fn replace(index: u32, remove: u32, first: u32, len: u32) -> SpliceEdit {
    Replace {
        index,
        remove,
        insert: (0..len).map(|i| id(first + i)).collect(),
    }
}
fn shift(index: u32, count: u32, dest_after_removal: u32) -> SpliceEdit {
    Move {
        index,
        count,
        dest_after_removal,
    }
}
fn save(name: &str, data: Vec<u32>) {
    let bytes: Vec<_> = data.into_iter().flat_map(u32::to_le_bytes).collect();
    std::fs::write(format!("{name}.bin"), bytes).unwrap()
}
fn base() -> SceneBase {
    SceneBase {
        acknowledged: 3,
        frozen: Some(4),
        head: 5,
    }
}
fn header() {
    let mut data = vec![];
    let current = base();
    let pending = PendingSplices::new(current, PARENT, ChildOrder::default());
    for i in 0..12 {
        let mut b = current;
        let mut p = PARENT;
        let mut head = 6;
        match i {
            1 => b.acknowledged = 0,
            2 => b.frozen = None,
            3 => b.frozen = Some(0),
            4 => b.head = 4,
            5 => p.slot += 1,
            6 => p.generation += 1,
            7 => head = 5,
            8 => head = 4,
            9 => head = u64::MAX,
            10 => b.acknowledged += 1 << 32,
            11 => b.frozen = Some((1 << 32) + 4),
            _ => {}
        }
        let ok = coalesce_splices(
            &pending,
            TurnSplices {
                base: b,
                parent: p,
                anchors: &[],
                edits: &[],
                head,
            },
        )
        .is_ok();
        data.extend([
            b.acknowledged as u32,
            (b.acknowledged >> 32) as u32,
            b.frozen.is_some() as u32,
            b.frozen.unwrap_or_default() as u32,
            (b.frozen.unwrap_or_default() >> 32) as u32,
            b.head as u32,
            p.slot,
            p.generation,
            head as u32,
            (head >> 32) as u32,
            ok as u32,
        ]);
    }
    save("base", data);
}
struct Replay {
    p: PendingSplices,
    original: ChildOrder,
    data: Vec<u32>,
}
impl Replay {
    fn step(&mut self, anchors: &[(u32, SlotId)], edits: &[SpliceEdit]) {
        let data = &mut self.data;
        data.extend([anchors.len() as u32, edits.len() as u32]);
        for &(i, h) in anchors {
            data.extend([i, h.slot]);
            assert_eq!(h, id(h.slot));
        }
        for e in edits {
            match e {
                Require { index, handle } => data.extend([0, *index, handle.slot, 0, 0]),
                Replace {
                    index,
                    remove,
                    insert,
                } => data.extend([
                    1,
                    *index,
                    *remove,
                    insert.first().map_or(0, |h| h.slot),
                    insert.len() as u32,
                ]),
                Move {
                    index,
                    count,
                    dest_after_removal,
                } => data.extend([2, *index, *count, *dest_after_removal, 0]),
            }
        }
        let b = self.p.base;
        let old = self.p.clone();
        let outcome = coalesce_splices(
            &self.p,
            TurnSplices {
                base: b,
                parent: PARENT,
                anchors,
                edits,
                head: b.head + 1,
            },
        );
        let status = match outcome {
            Ok(p) => {
                self.p = p;
                0
            }
            Err(CoreFault::StaleBase) => 18,
            _ => panic!(),
        };
        let p = &self.p;
        let mut compared = 0;
        let same = p.keeps(&self.original, &mut compared);
        let rec = p.records();
        data.extend([
            status,
            p.base.head as u32,
            p.order().len(),
            p.encoded_len() as u32,
            same as u32,
            compared as u32,
            rec.len() as u32,
            old.order().len(),
        ]);
        for order in [p.order(), old.order()] {
            for i in 0..order.len() {
                let h = order.get(i).unwrap();
                assert_eq!(h, id(h.slot));
                data.push(h.slot)
            }
        }
        for r in rec {
            assert_eq!(r.parent, PARENT);
            data.extend([r.index, r.remove_count, r.inserted_slice.len() as u32]);
            for h in r.inserted_slice {
                data.push(h.slot)
            }
        }
    }
}
mod tree;
fn main() {
    splices::release_trace();
    tree::collect();
    tree::contributions();
    header();
    let mut r = Replay {
        p: PendingSplices::new(base(), PARENT, ChildOrder::default()),
        original: ChildOrder::default(),
        data: vec![],
    };
    r.step(
        &[],
        &[
            replace(0, 0, 0, 7),
            replace(7, 0, 7, 9),
            replace(16, 0, 16, 16),
        ],
    );
    r.original = r.p.order().clone();
    r.p = PendingSplices::new(r.p.base, PARENT, r.original.clone());
    r.step(&[(0, id(0)), (31, id(31))], &[shift(3, 6, 23)]);
    r.step(&[], &[shift(23, 6, 3)]);
    r.step(&[], &[replace(8, 3, 8, 3)]);
    r.step(&[(32, id(0))], &[]);
    r.step(&[(2, id(8))], &[]);
    r.step(&[], &[shift(0, 0, 33)]);
    r.step(&[], &[shift(0, 0, 32), shift(2, 2, 2)]);
    r.step(&[], &[replace(u32::MAX, 1, 1, 0)]);
    r.step(
        &[],
        &[
            replace(0, 1, 39, 4),
            Require {
                index: 2,
                handle: id(9),
            },
        ],
    );
    r.step(
        &[],
        &[
            Require {
                index: 0,
                handle: id(0),
            },
            shift(16, 16, 0),
            shift(2, 3, 8),
        ],
    );
    // Replace part of a moved span before the base is monotone again.
    r.step(&[], &[replace(1, 2, 403, 2)]);
    r.step(&[], &[shift(31, 2, 0)]);
    // Finish the permutation on a fork. The replacement above must
    // survive after the monotone origin map becomes the live spans.
    let mut undo = Replay {
        p: r.p.clone(),
        original: r.original.clone(),
        data: r.data.clone(),
    };
    undo.step(&[], &[shift(8, 3, 2), shift(0, 16, 16)]);
    save("moves", undo.data);
    let mut seed = 0x9abc7654u32;
    let mut roll = |n| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) % n
    };
    for k in 0..96 {
        let n = r.p.order().len();
        let i = roll(n + 1);
        let count = roll((n - i).min(5) + 1);
        let e = if roll(2) == 0 {
            shift(i, count, roll(n - count + 1))
        } else {
            replace(i, count, k * 100 + 100, roll(5))
        };
        r.step(&[], &[e]);
    }
    r.step(&[], &[replace(0, r.p.order().len(), 0, 0)]);
    save("splices", r.data);
}
