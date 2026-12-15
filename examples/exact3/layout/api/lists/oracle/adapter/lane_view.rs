use crate::{
    AlignItems, FragmentArena, FragmentId, GridAlignment, LayoutPoint, LayoutSides, LayoutUnit,
    NodeKey, SpaceId,
};
use alloc::rc::Rc;
use core::cell::RefCell;
use lists_k::*;

// VALUES

#[derive(Default)]
pub struct LaneItemList {
    mem: Rc<RefCell<Vec<u64>>>,
    state: [u64; 2],
}
fn grow(mem: &mut Vec<u64>) {
    let n = mem.len().max(128).checked_mul(2).unwrap();
    assert!(n <= u32::MAX as usize);
    mem.resize(n, 0);
}
impl LaneItemList {
    fn call(&mut self, op: u32, index: usize, item: LaneItemRecord) {
        let mut a = self.mem.borrow_mut();
        loop {
            let code = la_lists_lane(
                &mut a,
                &mut self.state,
                op,
                index.try_into().unwrap(),
                item.start_lane.into(),
                item.span.into(),
                item.stack_start,
                item.outer_stack,
            )
            .unwrap();
            match code {
                0 => grow(&mut a),
                1 => break,
                _ => panic!("index out of bounds"),
            }
        }
    }
    pub fn with_capacity(cap: usize) -> Self {
        let mut list = Self::default();
        list.call(0, cap, Default::default());
        list
    }
    pub fn len(&self) -> usize {
        self.state[1] as usize
    }
    pub fn is_empty(&self) -> bool {
        la_lists_lane_empty(&self.state).unwrap()
    }
    pub fn push(&mut self, item: LaneItemRecord) {
        self.call(2, 0, item)
    }
    pub fn set(&mut self, i: usize, item: LaneItemRecord) {
        if u32::try_from(i).is_ok() {
            self.call(3, i, item)
        }
    }
    pub fn truncate(&mut self, n: usize) {
        if u32::try_from(n).is_ok() {
            self.call(4, n, Default::default())
        }
    }
    pub fn get(&self, i: usize) -> Option<LaneItemRecord> {
        let mut d = [0; 4];
        la_lists_lane_get(&self.mem.borrow(), &self.state, i.try_into().ok()?, &mut d)
            .unwrap()
            .then(|| LaneItemRecord {
                start_lane: d[0] as u16,
                span: d[1] as u16,
                stack_start: d[2] as i32,
                outer_stack: d[3] as i32,
            })
    }
}
impl Clone for LaneItemList {
    fn clone(&self) -> Self {
        let mut other = Self {
            mem: self.mem.clone(),
            state: self.state,
        };
        other.call(1, 0, Default::default());
        other
    }
}
impl Drop for LaneItemList {
    fn drop(&mut self) {
        self.call(5, 0, Default::default());
    }
}
impl PartialEq for LaneItemList {
    fn eq(&self, b: &Self) -> bool {
        la_lists_lane_same(&self.mem.borrow(), &self.state, &b.mem.borrow(), &b.state).unwrap()
    }
}
impl Eq for LaneItemList {}
impl core::fmt::Debug for LaneItemList {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_list()
            .entries((0..self.len()).map(|i| self.get(i).unwrap()))
            .finish()
    }
}

fn key(n: NodeKey) -> u64 {
    (u64::from(n.generation) << 32) | u64::from(n.index)
}
fn word_count(n: usize) -> u64 {
    u64::from(u32::try_from(n).expect("lane snapshot exhausted"))
}
fn span(a: &mut Vec<u64>, iter: impl IntoIterator<Item = u64>) -> u64 {
    let start = a.len();
    a.extend(iter);
    word_count(start) | (word_count(a.len() - start) << 32)
}
fn wire(v: &LanesRecord) -> Vec<u64> {
    let raw = |u: LayoutUnit| u.raw() as u32 as u64;
    let mut a = vec![0; 35];
    use GridAlignment::*;
    let (tag, align, safe) = match v.justify_items {
        Standard(x) => (0, x as u64, false),
        Safe(x) => (1, x as u64, true),
        SelfStart { safe } => (2, 0, safe),
        SelfEnd { safe } => (3, 0, safe),
        Left { safe } => (4, 0, safe),
        Right { safe } => (5, 0, safe),
    };
    a[..12].copy_from_slice(&[
        v.fragment.0.into(),
        v.space.0.into(),
        v.run_serial,
        v.grid_axis.into(),
        v.equal_tracks.into(),
        raw(v.grid_gap),
        raw(v.stack_gap),
        v.tolerance as u64,
        v.tolerance_infinite.into(),
        0,
        raw(v.content_start.x),
        raw(v.content_start.y),
    ]);
    for (p, s) in [(12, v.padding), (16, v.border)] {
        a[p..p + 4].copy_from_slice(&[s.top, s.right, s.bottom, s.left].map(raw));
    }
    a[20..27].copy_from_slice(&[
        tag,
        align,
        safe.into(),
        v.align_items as u64,
        v.overflow_contained.into(),
        v.tail_cursor.into(),
        v.tail_has_item,
    ]);
    a[28] = span(&mut a, v.track_starts.iter().map(|&x| x as u64));
    a[29] = span(&mut a, v.track_sizes.iter().copied().map(raw));
    let mut checks = vec![];
    for c in &v.checkpoints {
        let run = span(&mut a, c.running_pos.iter().map(|&x| x as u64));
        checks.extend([word_count(c.item_idx), c.cursor.into(), run, c.has_item]);
    }
    a[30] = word_count(a.len()) | (word_count(v.checkpoints.len()) << 32);
    a.extend(checks);
    a[31] = span(&mut a, v.tail_running_pos.iter().map(|&x| x as u64));
    a[32] = span(&mut a, v.items.mem.borrow().iter().copied());
    a[33..35].copy_from_slice(&v.items.state);
    a
}
pub(crate) trait LanesTable {
    fn get(&self, node: NodeKey) -> Option<Rc<LanesRecord>>;
    fn put(&mut self, node: NodeKey, value: Option<Rc<LanesRecord>>);
    fn containers(&self) -> Vec<NodeKey>;
    fn evict(&mut self, keys: &[u64]);
    fn pop_one(&mut self) -> bool;
}
#[derive(Default)]
struct Table {
    a: RefCell<Vec<u64>>,
    views: Vec<Option<Rc<LanesRecord>>>,
}
impl Table {
    fn slot(&self, node: NodeKey) -> usize {
        la_lists_table(&mut self.a.borrow_mut(), key(node), &[], 0).unwrap() as usize
    }
}
impl LanesTable for Table {
    fn get(&self, node: NodeKey) -> Option<Rc<LanesRecord>> {
        self.views.get(self.slot(node))?.clone()
    }
    fn put(&mut self, node: NodeKey, value: Option<Rc<LanesRecord>>) {
        let old = self.slot(node);
        let row = value.as_deref().map(wire).unwrap_or_default();
        let a = self.a.get_mut();
        let p = loop {
            let p = la_lists_table(a, key(node), &row, 1).unwrap();
            if p != u32::MAX {
                break p as usize;
            }
            grow(a);
        };
        if old != 0 {
            self.views[old] = None
        }
        if p != 0 {
            if self.views.len() <= p {
                self.views.resize(p + 1, None);
            }
            self.views[p] = value
        }
    }
    fn containers(&self) -> Vec<NodeKey> {
        let mut keys = vec![0; self.views.len()];
        let n = la_lists_containers(&self.a.borrow(), &mut keys).unwrap();
        keys[..n as usize]
            .iter()
            .map(|&x| NodeKey {
                index: x as u32,
                generation: (x >> 32) as u32,
            })
            .collect()
    }
    fn evict(&mut self, keys: &[u64]) {
        for k in keys {
            let p = la_lists_table(self.a.get_mut(), *k, &[], 0).unwrap();
            if p != 0 {
                self.views[p as usize] = None;
            }
        }
        la_lists_table(self.a.get_mut(), 0, keys, 3).unwrap();
    }
    fn pop_one(&mut self) -> bool {
        let p = la_lists_table(self.a.get_mut(), 0, &[], 2).unwrap();
        if p != 0 {
            self.views[p as usize] = None;
        }
        p != 0
    }
}
impl FragmentArena {
    pub fn lanes_record(&self, node: NodeKey) -> Option<Rc<LanesRecord>> {
        self.store.borrow().lanes.as_ref()?.get(node)
    }
    pub fn set_lanes_record(&self, node: NodeKey, record: Option<Rc<LanesRecord>>) {
        let mut s = self.store.borrow_mut();
        if record.is_some() {
            s.lanes.get_or_insert_with(|| Box::<Table>::default());
        }
        if let Some(t) = s.lanes.as_mut() {
            t.put(node, record)
        }
    }
    pub(crate) fn evict_lanes_records(&self, keep: &impl Fn(NodeKey) -> bool) {
        let nodes = self
            .store
            .borrow()
            .lanes
            .as_ref()
            .map(|t| t.containers())
            .unwrap_or_default();
        let gone = nodes
            .into_iter()
            .filter(|&n| !keep(n))
            .map(key)
            .collect::<Vec<_>>();
        if let Some(t) = self.store.borrow_mut().lanes.as_mut() {
            t.evict(&gone)
        }
    }
}
