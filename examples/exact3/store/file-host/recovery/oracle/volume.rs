// Compile once per implementation. A write records the actual image sent
// to the web codec, before success or failure of the physical write.
use super::{Slot, Event, Snapshot};
use std::{cell::RefCell, io};

const UNIT: usize = 4096;
const HEADS: usize = 3;
type Layout = u64;

fn layout_slot_bytes(head: Slot, is_head: bool, layout: &Layout) -> (Slot, u64) {
    assert!(is_head);
    (head, *layout)
}

#[derive(Default)]
struct Names {
    operations: RefCell<Vec<Event>>,
    armed: bool,
    fail: usize,
}

impl Names {
    fn arm(&mut self) {
        assert!(!self.armed);
        self.armed = true;
    }
    fn attempt(&self, event: Event) -> io::Result<()> {
        let mut log = self.operations.borrow_mut();
        log.push(event);
        if log.len() == self.fail {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "cut"));
        }
        Ok(())
    }
    fn put(&mut self, _: &(), at: u64, bytes: &(Slot, u64)) -> io::Result<()> {
        assert!(std::mem::take(&mut self.armed));
        self.attempt(Event::Put(at, bytes.0, bytes.1))
    }
    fn barrier(&mut self, _: &()) -> io::Result<()> {
        assert!(!self.armed);
        self.attempt(Event::Barrier)
    }
}

struct Volume {
    root: Slot,
    heads: [Option<Slot>; 4],
    slots: (),
    layout: Layout,
    head_generation: u64,
    durable_head: Option<usize>,
    first_head: Option<usize>,
    head_resolution: Option<heads::Resolution>,
    names: Names,
    seed: &'static str,
}

impl Volume {
    fn seeded(&self, key: &str) -> bool { key == self.seed }
    fn ends(&self) -> io::Result<[u64; 2]> {
        self.names.attempt(Event::Ends)?;
        Ok([13, 37])
    }
}

mod heads {
    // HEAD_IMPLEMENTATION
}

pub fn run(mode: u32, target: usize, current: u64, class: Option<(usize, usize)>,
           first: Option<usize>, durable: Option<usize>, fail: usize, seed: &'static str)
           -> Vec<Snapshot> {
    let mut v = Volume {
        root: Slot { generation: 77, payload: 99, ..Slot::default() },
        slots: (),
        layout: 21,
        heads: std::array::from_fn(|i| Some(Slot {
            root: 77, generation: 7+i as u64, payload: 43+i as u64, ends: [13,37],
            ..Slot::default()
        })),
        first_head: first,
        durable_head: durable,
        head_generation: current,
        head_resolution: class.map(|(newest, oldest)| heads::Resolution {
            newest, oldest, layout: 151,
        }),
        names: Names { fail, ..Names::default() },
        seed,
    };
    let mut out = Vec::new();
    for _ in 0..2 {
        let selected = v.head_slot();
        let pair = v.require_head_pair().err().map(|e| e.kind());
        let result = match mode {
            0 => v.write_head(target),
            1 => v.sync_head(target),
            2 => v.resolve_heads(),
            _ => unreachable!(),
        };
        assert!(!v.names.armed);
        out.push(Snapshot {
            error: result.err().map(|e| (e.kind(),e.to_string())),
            slots: v.heads,
            current: v.head_generation,
            durable: v.durable_head,
            class: v.head_resolution.as_ref().map(|c| (c.newest, c.oldest, c.layout)),
            calls: v.names.operations.take(),
            covered: v.durable_covers([13,37]),
            selected, pair,
        });
        v.names.fail = 0;
    }
    out
}
