use super::{save, CoreFault, SlotId};
use exact_core::order_tree::CountedOrderTree;

#[derive(Default)]
struct Trace {
    tree: CountedOrderTree,
    data: Vec<u32>,
}

fn error(e: CoreFault) -> u32 {
    match e {
        CoreFault::OutOfBounds => 10,
        CoreFault::IntegerOverflow => 16,
        CoreFault::StaleBase => 18,
        _ => panic!("{e:?}"),
    }
}

impl Trace {
    fn step(&mut self, op: u32, at: u32, h: SlotId, width: u32) {
        let t = &mut self.tree;
        let old = t.clone();
        let reply = match op {
            0 => t.insert_at(at, h, width).map(|pos| (pos, 0, width)),
            1 => t.remove(h).map(|(pos, n)| (pos, 0, n)),
            2 => t.move_to_post_removal(h, at),
            3 => t
                .rank_logical(h)
                .map(|pos| (pos, t.rank_rendered(h).unwrap(), 0)),
            4 => t.select_logical(at).map(|s| (s.slot, s.generation, 0)),
            5 => t
                .select_rendered(at)
                .map(|(s, n)| (s.slot, s.generation, n)),
            _ => unreachable!(),
        };
        let (status, a, b, c) = match reply {
            Ok((a, b, c)) => (0, a, b, c),
            Err(e) => (error(e), 0, 0, 0),
        };
        self.data.extend([
            op,
            at,
            h.slot,
            h.generation,
            width,
            status,
            a,
            b,
            c,
            t.len(),
            t.rendered_len(),
        ]);
        if t.is_empty() {
            self.data.extend([0; 5])
        } else {
            let which = (at ^ h.slot ^ width) % t.len();
            let id = t.select_logical(which).unwrap();
            let rank = t.rank_rendered(id).unwrap();
            assert_eq!(t.rank_logical(id), Ok(which));
            self.data
                .extend([which, id.slot, id.generation, rank, t.iter().len() as u32]);
        }
        let pos = old.len() / 2;
        if let Ok(id) = old.select_logical(pos) {
            self.data.extend([id.slot, id.generation]);
        } else {
            self.data.extend([0; 2]);
        }
    }
}

pub fn collect() {
    let mut trace = Trace::default();
    let h = SlotId::initial(7);
    let stale = SlotId {
        slot: 7,
        generation: 9,
    };
    let marker = SlotId::initial(17);
    trace.step(4, 0, h, 0);
    trace.step(3, 0, h, 0);
    trace.step(2, 0, h, 0);
    trace.step(0, 0, h, u32::MAX);
    trace.step(0, 2, stale, 1);
    trace.step(0, 2, marker, 1);
    trace.step(0, 2, marker, 0);
    trace.step(1, 0, stale, 0);
    trace.step(0, 0, marker, 0);
    trace.step(5, u32::MAX - 1, h, 0);
    trace.step(5, u32::MAX, h, 0);
    trace.step(1, 0, h, 0);
    trace.step(4, 0, h, 0);
    trace.step(1, 0, marker, 0);
    save("limits", trace.data);

    let mut trace = Trace::default();
    let mut random = 99u32;
    let mut roll = || {
        random = random.wrapping_mul(1664525).wrapping_add(1013904223);
        random
    };
    let mut live = vec![];
    for i in 0..68 {
        let at = roll() % (i + 1);
        let id = SlotId {
            slot: i,
            generation: 11,
        };
        trace.step(0, at, id, roll() % 4);
        live.insert(at as usize, id);
    }
    for at in [0, 34, 68, 900] {
        trace.step(
            0,
            at,
            SlotId {
                slot: 7,
                generation: 11,
            },
            1,
        );
        trace.step(0, at, stale, 1);
    }
    trace.step(0, 900, SlotId::initial(5000), 1);
    trace.step(3, 0, stale, 0);
    trace.step(2, 0, stale, 0);
    for i in 0..136 {
        let at = roll() as usize % live.len();
        let id = live.remove(at);
        if i % 2 == 0 {
            let dest = roll() as usize % (live.len() + 1);
            trace.step(2, dest as u32, id, 0);
            live.insert(dest, id);
        } else {
            trace.step(1, 0, id, 0);
        }
    }
    save("tree", trace.data);
}

pub fn contributions() {
    use exact_core::splices::SpliceEdit::*;
    let id = |slot| SlotId {
        slot,
        generation: 7,
    };
    let mut t = CountedOrderTree::default();
    let mut data = vec![];
    for (op, index, slot, first, n) in [
        (0, 0, 10, 0, 1),
        (0, 1, 11, 0, 0),
        (0, 2, 12, 1, 3),
        (0, 3, 13, 4, 1),
        (2, 3, 11, 0, 0),
        (2, 2, 12, 0, 0),
        (2, 2, 12, 0, 0),
        (1, 0, 11, 0, 0),
        (1, 0, 12, 0, 0),
        (1, 0, 12, 0, 0),
        (0, 1, 13, 6, 2),
        (2, 3, 10, 0, 0),
        (0, 2, 14, 100, 2),
        (1, 0, 10, 0, 0),
    ] {
        let handle = id(slot);
        let result = match op {
            0 => t.insert_contribution(index, handle, (first..first + n).map(id).collect()),
            1 => t.remove_contribution(handle),
            _ => t.move_contribution(handle, index),
        };
        data.extend([op, index, slot, first, n]);
        data.extend(match result {
            Err(e) => [error(e), 0, 0, 0, 0],
            Ok(None) => [0; 5],
            Ok(Some(Replace {
                index,
                remove,
                insert,
            })) => {
                assert_eq!(insert, (first..first + n).map(id).collect::<Vec<_>>());
                [0, 1, index, remove, insert.len() as u32]
            }
            Ok(Some(Move {
                index,
                count,
                dest_after_removal,
            })) => [0, 2, index, count, dest_after_removal],
            _ => unreachable!(),
        });
    }
    save("contributions", data);
}
