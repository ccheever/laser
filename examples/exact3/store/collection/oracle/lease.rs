use crate::{fixture::*, vector};
use exact_collection_api::{ordered::Map, *};
use std::cell::Cell;
#[derive(Clone)]
struct View {
    head: u64,
    anchor: Option<Located>,
    low: Edge,
    high: Edge,
    rows: Map<Vec<u8>, Held>,
    keys: Map<Vec<u8>, Vec<u8>>,
}
#[derive(Clone)]
struct Held {
    value: Presented,
}
impl View {
    fn rows(&self) -> impl Iterator<Item = &Presented> {
        self.rows.values().map(|v| &v.value)
    }
    fn same(&self, v: &Self) -> bool {
        self.head == v.head
    }
    fn reuse(&self, d: &Demand) -> Option<Self> {
        (d.before == 1).then(|| self.clone())
    }
}
mod change {
    pub struct Point {
        pub position: Option<super::Position>,
    }
    pub fn diff(_: &super::View, _: &super::View) -> super::Edits {
        vec![]
    }
}
/*lease*/
#[derive(Default)]
struct Window {
    lease: Option<Box<Lease>>,
    serial: u64,
    grant: u64,
}
impl Window {
    fn active_mut(&mut self) -> &mut Lease {
        self.lease.as_deref_mut().unwrap()
    }
}
struct Reader {
    collection: &'static Collection<'static>,
    keys: crate::SpanKeys,
}
impl Reader {
    fn new(_: &Driver, d: &Demand) -> Result<Self, Refusal> {
        Ok(Self {
            collection: &SCHEMA.collections[0],
            keys: crate::SpanKeys {
                prefix: vec![d.collection as u8],
                lo: vec![],
                hi: vec![],
            },
        })
    }
}
#[derive(Default)]
struct Driver {
    window: Window,
    uncertain: Cell<bool>,
    head: u64,
    fail: bool,
    requests: Cell<u8>,
}
impl Driver {
    fn lease(&self, _: u64) -> Result<&Lease, Refusal> {
        self.window.lease.as_deref().ok_or(Refusal::LostAuthority)
    }
    fn prepare_view(
        &self,
        d: &Demand,
        _: Option<&Lease>,
        reuse: bool,
        stationary: bool,
    ) -> Result<(View, (CollectionId, Vec<u8>)), Refusal> {
        self.requests
            .set(1 + 2 * reuse as u8 + 4 * stationary as u8);
        if self.fail {
            return Err(Refusal::Busy);
        }
        Ok((
            View {
                head: self.head,
                anchor: None,
                low: Edge {
                    cut: Cut::Low,
                    state: EdgeState::Loaded,
                },
                high: Edge {
                    cut: Cut::High,
                    state: EdgeState::Loaded,
                },
                rows: Map::new(),
                keys: Map::new(),
            },
            (d.collection, vec![d.collection as u8]),
        ))
    }
    /*open*/
    /*move*/
    /*credit*/
}
/*issue*/
fn snapshot(t: &mut Vec<u8>, d: &Driver, r: Result<Option<Receipt>, Refusal>) {
    t.push(d.requests.replace(0));
    match r {
        Ok(Some(receipt)) => t.extend([
            if matches!(receipt.changes, Changes::Edit(_)) {
                2
            } else {
                1
            },
            receipt.base as u8,
            receipt.next as u8,
            receipt.generation as u8,
        ]),
        Ok(None) => t.push(0),
        Err(Refusal::Busy) => t.push(3),
        Err(Refusal::Exhausted) => t.push(4),
        _ => panic!(),
    }
    let l = d.lease(1).unwrap();
    t.extend([
        l.revision as u8,
        l.generation as u8,
        l.presented.as_ref().map_or(0, |v| v.0 as u8),
        l.flight.map_or(0, |v| v.0 as u8),
        l.refresh as u8,
        (l.view.low.state == EdgeState::Filling) as u8,
        (l.view.high.state == EdgeState::Filling) as u8,
    ])
}
pub fn cases() {
    for mode in 0..64u8 {
        let mut d = Driver::default();
        let mut t = vec![mode];
        let mut input = demand(Anchor::Start);
        input.before = 0;
        let r = d.open_for(9, input.clone());
        snapshot(&mut t, &d, r.map(Some));
        if mode & 1 != 0 {
            let r = d.return_credit(1, 1);
            snapshot(&mut t, &d, r);
        }
        d.window.active_mut().refresh = mode & 2 != 0;
        d.head = (mode >> 2 & 1) as u64;
        d.fail = mode & 8 != 0;
        if mode & 16 != 0 {
            input.before = if mode & 32 != 0 { 1 } else { 2 };
            input.velocity_rows_per_second = if mode & 4 != 0 { -1. } else { 1. };
            let r = d.move_to(1, input);
            snapshot(&mut t, &d, r);
        } else {
            let r = d.take_receipt(1);
            snapshot(&mut t, &d, r);
        }
        for base in [if mode & 32 != 0 { 7 } else { 1 }, 0, 2, 3] {
            let r = d.return_credit(1, base);
            snapshot(&mut t, &d, r);
            d.fail = false;
        }
        vector("lease", &[&t])
    }
}
