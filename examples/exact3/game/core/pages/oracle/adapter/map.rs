//! Paged resources and deterministic keyed access (LLP 1183 D4).
use crate::data::{Data, DecodeError, Field, Reader, Record, SavedField, Shape, Writer};
use crate::paged_index::Index;
use crate::{Registration, Resource};
pub use exact_game_store::{PagedDifference, PagedMut, PagedPage, PagedVec};

/// Supplies a content hash and retained difference covering every saved field.
pub trait PagedResource: Resource {
    fn paged_hash(&self, cached: bool) -> u64;
    /// The first differing saved field, with its index or key, from retained roots.
    fn paged_difference(&self, other: &Self) -> Option<PagedDifference>;
}
pub(crate) type PagedDiff =
    fn(&dyn crate::AnyResource, &dyn crate::AnyResource) -> Option<PagedDifference>;
pub(crate) type PagedOps = (u64, PagedHash, PagedDiff, PagedCheck);
type PagedCheck = fn(&Registration) -> Result<(), crate::SimError>;
mod hash;
pub(crate) use hash::PagedHash;
use crate::pages_abi::*;
mod blocks;
use blocks::Blocks;
impl Registration {
    pub fn paged<R: PagedResource>(mut self) -> Self {
        let install = gc_pages_hook(R::ID, R::ID, 1, false).unwrap();
        assert_eq!(install.command, 1);
        let hash = PagedHash::register::<R>(|v, cached| {
            let req = gc_pages_hook(R::ID, R::ID, 2, cached).unwrap();
            assert_eq!(req.command, 2);
            v.as_any()
                .downcast_ref::<R>()
                .unwrap()
                .paged_hash(req.cached != 0)
        });
        let diff: PagedDiff = |a, b| {
            let req = gc_pages_hook(R::ID, R::ID, 3, false).unwrap();
            assert_eq!(req.command, 3);
            a.as_any()
                .downcast_ref::<R>()
                .unwrap()
                .paged_difference(b.as_any().downcast_ref::<R>().unwrap())
        };
        self.paged.push((install.id, hash, diff, check));
        self
    }
}
fn check(registration: &Registration) -> Result<(), crate::SimError> {
    let declared: Vec<_> = registration.paged.iter().map(|r| r.0).collect();
    let listed: Vec<_> = registration
        .lists
        .iter()
        .flat_map(|l| l.resources)
        .map(|r| r.id)
        .collect();
    let index = gc_registration_paged(&listed, &registration.content, &declared).unwrap();
    if index as usize != declared.len() {
        return Err(crate::SimError::Shape { what: "paged resource declaration invalid; register its list and declare it paged once, without content" });
    }
    Ok(())
}
pub struct PagedMap<K: Data + Copy + Ord + 'static, V: Data + Copy + 'static> {
    state: GcPagesControl,
    index: Index<K>,
    rows: Option<Blocks<Entry<K, V>>>,
    unit: Option<V>,
}
/// Structural faults retained by the paged map checks.
#[cfg(debug_assertions)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MapFault {
    ForgetPoison,
    KeepVacancies,
    Allocation,
    ShareRows,
    TouchedSlots,
    IdentityEq,
    MarkChanges,
    WalkAll,
    RangeFromFirst,
    RangeSeeksEachLeaf,
    ChangesUnaligned,
}
impl<K: Data + Copy + Ord + 'static, V: Data + Copy + 'static> Clone for PagedMap<K, V> {
    fn clone(&self) -> Self {
        self.check();
        Self {
            state: gc_pages_control(Self::SET).unwrap(),
            index: self.index.clone(),
            rows: self.rows.clone(),
            unit: self.unit,
        }
    }
}
impl<K: Data + Copy + Ord + 'static, V: Data + Copy + 'static> Default for PagedMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}
impl<K: Data + Copy + Ord + 'static, V: Data + Copy + 'static> PartialEq for PagedMap<K, V> {
    fn eq(&self, other: &Self) -> bool {
        match gc_pages_equivalence(self.state, self.len() as u32, other.len() as u32).unwrap() {
            0 => false,
            2 => self.rows == other.rows,
            _ => self.walk_changes(other, |_| {}).is_none(),
        }
    }
}
impl<K: Data + Copy + Ord + 'static, V: Data + Copy + 'static> PagedMap<K, V> {
    const SET: bool = std::mem::size_of::<V>() == 0;
    pub fn new() -> Self {
        let state = gc_pages_control(Self::SET).unwrap();
        Self {
            state,
            index: Index::new(),
            rows: gc_pages_uses_rows(state).unwrap().then(Blocks::keyed),
            unit: None,
        }
    }
    fn rows(&self) -> &Blocks<Entry<K, V>> {
        self.rows.as_ref().unwrap()
    }
    fn rows_mut(&mut self) -> &mut Blocks<Entry<K, V>> {
        self.rows.as_mut().unwrap()
    }
    fn at<'a>(&'a self, key: &'a K, slot: u32) -> (&'a K, &'a V) {
        if gc_pages_uses_rows(self.state).unwrap() {
            self.rows().fields(slot).unwrap()
        } else {
            (key, self.unit.as_ref().unwrap())
        }
    }
    fn check(&self) {
        assert!(
            gc_pages_allowed(self.state).unwrap(),
            "the paged map is poisoned by an unwound mutation; open a checkpoint"
        );
    }
    fn fault_is(&self, n: u8) -> bool {
        gc_pages_fault(self.state, n as u32).unwrap()
    }
    #[cfg(debug_assertions)]
    pub fn inject(&mut self, fault: MapFault) {
        self.state = gc_paged_map_inject(self.state, fault as u32).unwrap();
        let state = self.state;
        if gc_pages_store_fault(state).unwrap() != 0 {
            self.rows_mut().inject(state);
        }
    }
    #[cfg(debug_assertions)]
    pub fn storage_rows(&self) -> u32 {
        if gc_pages_uses_rows(self.state).unwrap() {
            self.rows().len()
        } else {
            self.len() as u32
        }
    }
    pub fn len(&self) -> usize {
        self.check();
        self.index.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn contains_key(&self, key: &K) -> bool {
        self.check();
        self.index.get(key).is_some()
    }
    pub fn get(&self, key: &K) -> Option<&V> {
        self.check();
        self.index.get(key).map(|(k, i)| self.at(k, i).1)
    }
    fn stored(&self, key: &K) -> Option<Entry<K, V>> {
        let (k, i) = self.index.get(key)?;
        let (&key, &value) = self.at(k, i);
        Some(Entry { key, value })
    }
    // Typed effects. The only state that survives an aborted callback
    // is the poison flag already installed from the K request.
    fn turn(
        &mut self,
        op: u32,
        mut key: Option<K>,
        mut value: Option<V>,
        mut init: Option<&mut dyn FnMut() -> V>,
        mut update: Option<&mut dyn FnMut(&mut V)>,
        mut accept: Option<&mut dyn FnMut(&K) -> bool>,
    ) -> (bool, Option<(K, V)>) {
        let mut t = gc_pages_open_turn(
            &mut self.state,
            op,
            self.rows.as_ref().map_or(0, Blocks::len),
        )
        .unwrap();
        let mut old = None;
        let mut moved = None;
        loop {
            let mut slot = 0;
            let mut present = false;
            match t.command {
                0 => return (t.found != 0, old),
                1 => {
                    if let Some((_, i)) = self.index.get(key.as_ref().unwrap()) {
                        slot = i;
                        present = true
                    }
                }
                2 => {
                    value = Some(init.take().unwrap()());
                    slot = self.rows.as_ref().map_or(0, Blocks::len)
                }
                3 => {
                    if let Some(i) = self.index.insert_if_absent(key.unwrap(), t.slot) {
                        slot = i;
                        present = true
                    }
                }
                4 | 5 => {
                    let removed = if t.command == 5 {
                        self.index.pop_first()
                    } else {
                        self.index.remove_entry(key.as_ref().unwrap())
                    };
                    if let Some((k, i)) = removed {
                        key = Some(k);
                        slot = i;
                        present = true
                    }
                }
                6 => present = self.index.first_key().is_some_and(accept.take().unwrap()),
                7 => update.take().unwrap()(self.unit.as_mut().unwrap()),
                8 => {
                    let mut value=self.rows().get(t.slot).unwrap().value;
                    update.take().unwrap()(&mut value);
                    self.rows_mut().replace(t.slot, value);
                }
                9 => self.index.update_slot(&moved.take().unwrap(), t.slot),
                11 => old = Some((key.unwrap(), self.unit.unwrap())),
                12 => panic!("seeded allocation failure"),
                13 => {
                    old = Some((key.unwrap(), self.rows().get(t.slot).unwrap().value));
                    self.rows_mut().erase(t.slot);
                }
                14 => {
                    let _held = self.fault_is(3).then(|| self.rows.clone());
                    let (removed, tail) = self.rows_mut().swap_remove_pair(t.slot).unwrap();
                    old = Some((key.unwrap(), removed.value));
                    moved = tail.map(|r| r.key);
                    present = moved.is_some();
                }
                15 => old = Some((key.unwrap(), self.unit.replace(value.unwrap()).unwrap())),
                16 => {
                    old = Some((
                        key.unwrap(),
                        self.rows_mut().replace(t.slot, value.unwrap()),
                    ))
                }
                17 => self.unit = value,
                18 => {
                    let _held = self.fault_is(3).then(|| self.rows.clone());
                    self.rows_mut().push(Entry {
                        key: key.unwrap(),
                        value: value.unwrap(),
                    })
                }
                _ => unreachable!(),
            }
            t = gc_pages_next_turn(&mut self.state, &t, present, slot).unwrap();
        }
    }
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.check();
        self.turn(0, Some(key), Some(value), None, None, None)
            .1
            .map(|p| p.1)
    }
    fn insert_row(&mut self, key: K, value: V) -> Option<V> {
        self.turn(5, Some(key), Some(value), None, None, None)
            .1
            .map(|p| p.1)
    }
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.check();
        self.turn(1, Some(*key), None, None, None, None)
            .1
            .map(|p| p.1)
    }
    pub fn pop_first_if(&mut self, pred: impl FnOnce(&K) -> bool) -> Option<(K, V)> {
        self.check();
        let mut pred = Some(pred);
        self.turn(
            2,
            None,
            None,
            None,
            None,
            Some(&mut |k| pred.take().unwrap()(k)),
        )
        .1
    }
    pub fn update(&mut self, key: &K, f: impl FnOnce(&mut V)) -> bool {
        self.check();
        let mut f = Some(f);
        self.turn(
            3,
            Some(*key),
            None,
            None,
            Some(&mut |v| f.take().unwrap()(v)),
            None,
        )
        .0
    }
    pub fn upsert(
        &mut self,
        key: K,
        initial: impl FnOnce() -> V,
        update: impl FnOnce(&mut V),
    ) -> bool {
        self.check();
        let mut initial = Some(initial);
        let mut update = Some(update);
        self.turn(
            4,
            Some(key),
            None,
            Some(&mut || initial.take().unwrap()()),
            Some(&mut |v| update.take().unwrap()(v)),
            None,
        )
        .0
    }
    pub fn retain(&mut self, mut pred: impl FnMut(&K, &V) -> bool) {
        let mut s = gc_pages_select(self.len() as u32).unwrap();
        let mut keys: Option<Blocks<Entry<K, u32>>> = None;
        let mut key = None;
        {
            let mut iter = self.iter();
            while matches!(s.command, 1 | 2) {
                let mut keep = false;
                match s.command {
                    1 => {
                        let (k, v) = iter.next().unwrap();
                        key = Some(*k);
                        keep = pred(k, v);
                    }
                    2 => keys.get_or_insert_with(Blocks::keyed).push(Entry {
                        key: key.take().unwrap(),
                        value: s.rejected,
                    }),
                    _ => unreachable!(),
                }
                s = gc_pages_selected(s, keep).unwrap();
            }
        }
        while s.command == 3 {
            let rejected = keys.as_ref().unwrap().get(s.next).unwrap();
            self.remove(&rejected.key);
            s = gc_pages_selected(s, false).unwrap();
        }
    }
    pub fn first_key(&self) -> Option<&K> {
        self.check();
        self.index.first_key()
    }
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.entries(None)
    }
    fn entries(&self, from: Option<&K>) -> impl Iterator<Item = (&K, &V)> {
        self.check();
        let plan = gc_pages_range_plan(self.state, from.is_some()).unwrap();
        self.index
            .range(from.filter(|_| plan.bound != 0), plan.reseek != 0)
            .map(|(k, i)| self.at(k, i))
    }
    pub fn range(&self, from: &K) -> impl Iterator<Item = (&K, &V)> + '_ {
        self.entries(Some(from))
    }
    pub fn digest(&self, cached: bool) -> u64 {
        self.check();
        if gc_pages_uses_rows(self.state).unwrap() {
            return self.rows().digest(cached);
        }
        let mut bytes = Writer::new();
        self.index.digest(cached, &mut |&key| {
            bytes.clear();
            Entry {
                key,
                value: self.unit.unwrap(),
            }
            .encode(&mut bytes);
            gc_pages_entry_digest(bytes.as_bytes()).unwrap()
        })
    }
    pub fn changes(&self, before: &Self, visit: impl FnMut(K)) {
        self.walk_changes(before, visit);
    }
    fn walk_changes(
        &self,
        before: &Self,
        mut visit: impl FnMut(K),
    ) -> Option<(K, GcPagesObservation)> {
        let mut first = None;
        self.check();
        before.check();
        let (mut a, mut b) = (Writer::new(), Writer::new());
        let mut compare = |now: Option<Entry<K, V>>, was: Option<Entry<K, V>>| {
            #[cfg(debug_assertions)]
            self.work().add(exact_game_store::Count::RowMarksProbed, 1);
            a.clear();
            b.clear();
            now.encode(&mut a);
            was.encode(&mut b);
            let reply = gc_pages_observe(
                self.state,
                a.as_bytes(),
                b.as_bytes(),
                now.is_some(),
                was.is_some(),
                first.is_some(),
            )
            .unwrap();
            let key = match reply.visit {
                0 => return,
                1 => now.unwrap().key,
                2 => was.unwrap().key,
                _ => unreachable!(),
            };
            if reply.left != 0 {
                first = Some((key, reply));
            }
            visit(key);
        };
        let stream = gc_pages_diff_stream(
            self.state,
            before.state,
            self.depth() as u32,
            before.depth() as u32,
        )
        .unwrap();
        match stream {
            1 => {
                let mut candidates = Index::new();
                self.rows().changes(before.rows(), |i| {
                    let mut request = 1;
                    let mut row = None;
                    while request != 0 {
                        match request {
                            1 => row = self.rows().get(i),
                            2 => row = before.rows().get(i),
                            3 | 4 => {
                                candidates.insert_if_absent(row.take().unwrap().key, 0);
                            }
                            _ => unreachable!(),
                        }
                        request = gc_pages_borrow_key(request, row.is_some()).unwrap();
                    }
                });
                for (key, _) in candidates.range(None, false) {
                    compare(self.stored(key), before.stored(key))
                }
            }
            2 | 3 => {
                let skip = stream == 2;
                self.index.changes(&before.index, skip, &mut |now, was| {
                    compare(
                        now.map(|key| Entry {
                            key,
                            value: self.unit.unwrap(),
                        }),
                        was.map(|key| Entry {
                            key,
                            value: before.unit.unwrap(),
                        }),
                    )
                });
            }
            _ => unreachable!(),
        }
        first
    }
    pub fn first_difference(&self, other: &Self, field: Vec<u32>) -> Option<PagedDifference> {
        let (key, reply) = self.walk_changes(other, |_| {})?;
        let (a, b) = (self.stored(&key), other.stored(&key));
        let source = |side| match side {
            1 => &a.as_ref().unwrap().key,
            2 => &b.as_ref().unwrap().key,
            _ => unreachable!(),
        };
        Some(PagedDifference::keyed(
            field,
            (source(reply.left), a.as_ref().map(|e| &e.value)),
            (source(reply.right), b.as_ref().map(|e| &e.value)),
        ))
    }
    pub fn depth(&self) -> usize {
        self.index.depth()
    }
    #[cfg(debug_assertions)]
    pub fn directory_work(&self) -> exact_game_store::Work {
        self.index.work.clone()
    }
    #[cfg(debug_assertions)]
    pub fn work(&self) -> exact_game_store::Work {
        if gc_pages_uses_rows(self.state).unwrap() {
            self.rows().work()
        } else {
            self.directory_work()
        }
    }
}
fn descriptor<K: Data, V: Data>(entry: bool) -> Shape {
    const NAMES: [&str; 5] = ["PagedMap", "Entry", "entries", "key", "value"];
    let mut fields = Vec::new();
    loop {
        let f = gc_pages_field(entry, fields.len() as u32).unwrap();
        let shape = match f.child {
            0 => {
                return Shape::Record(Record {
                    id: f.id,
                    name: NAMES[f.title as usize],
                    fields,
                    retired: Default::default(),
                })
            }
            1 => Shape::Seq(Box::new(Entry::<K, V>::shape()), crate::data::Cap::NONE),
            2 => K::shape(),
            3 => V::shape(),
            _ => unreachable!(),
        };
        fields.push(Field {
            tag: f.tag,
            name: NAMES[f.name as usize],
            shape,
            default: None,
        });
    }
}
fn encode_entries<'a, K: Data + 'a, V: Data + 'a>(
    count: u32,
    mut rows: impl Iterator<Item = (&'a K, &'a V)>,
    w: &mut Writer,
) {
    let mut state = gc_pages_wire(count).unwrap();
    let mut v = None;
    while state.command != 0 {
        match state.command {
            1 => {
                let (key, value) = rows.next().unwrap();
                key.encode(w);
                v = Some(value)
            }
            2 => v.take().unwrap().encode(w),
            _ => unreachable!(),
        }
        state = gc_pages_field_done(state, false, 0).unwrap();
    }
}
impl<K: Data + Copy + Ord + 'static, V: Data + Copy + 'static> Data for PagedMap<K, V> {
    fn encode(&self, w: &mut Writer) {
        let n = self.len();
        w.len(n);
        encode_entries(n as u32, self.iter(), w);
    }
    fn decode(r: &mut Reader) -> Result<Self, DecodeError> {
        let mut map = Self::new();
        let mut state = gc_pages_wire(r.count()? as u32).unwrap();
        let (mut key, mut value, mut at) = (None, None, 0);
        while state.command != 0 {
            let mut order = 0;
            match state.command {
                1 => {
                    at = r.position();
                    let k = K::decode(r)?;
                    if let Some(last) = key {
                        order = (K::cmp(&last, &k) as i32 + 2) as u32
                    }
                    key = Some(k);
                }
                2 => value = Some(V::decode(r)?),
                3 => {
                    map.insert(key.unwrap(), value.take().unwrap());
                }
                4 => {
                    return Err(DecodeError::Invalid {
                        at,
                        what: "paged keys must be unique and ascending; save the map in key order",
                    })
                }
                _ => unreachable!(),
            }
            state = gc_pages_field_done(state, true, order).unwrap();
        }
        Ok(map)
    }
    fn shape() -> Shape {
        descriptor::<K, V>(false)
    }
}
impl<K: Data + Copy + Ord + 'static, V: Data + Copy + 'static> SavedField for PagedMap<K, V> {
    const INLINE: bool = MAP_INLINE;
}
include!(env!("PAGES_CONSTANTS"));
#[derive(Clone, Copy)]
struct Entry<K, V> {
    key: K,
    value: V,
}
impl<K: Data + Copy + 'static, V: Data + Copy + 'static> blocks::Payload for Entry<K, V> {
    type Key = K;
    type Value = V;
    fn split(self) -> (K, V) {
        (self.key, self.value)
    }
    fn pair(key: K, value: V) -> Self {
        Self { key, value }
    }
}
impl<K: Data, V: Data> Data for Entry<K, V> {
    fn encode(&self, w: &mut Writer) {
        encode_entries(1, std::iter::once((&self.key, &self.value)), w)
    }
    fn decode(r: &mut Reader) -> Result<Self, DecodeError> {
        let mut s = gc_pages_wire(1).unwrap();
        let (mut key, mut value) = (None, None);
        while s.command != 0 {
            match s.command {
                1 => key = Some(K::decode(r)?),
                2 => value = Some(V::decode(r)?),
                _ => unreachable!(),
            }
            s = gc_pages_field_done(s, false, 0).unwrap();
        }
        Ok(Self {
            key: key.unwrap(),
            value: value.unwrap(),
        })
    }
    fn shape() -> Shape {
        descriptor::<K, V>(true)
    }
}
pub type EntityMap<V> = PagedMap<exact_game_store::Entity, V>;
pub fn prune_dead_entities<V: Data + Copy + 'static>(
    map: &mut EntityMap<V>,
    alive: impl Fn(exact_game_store::Entity) -> bool,
) -> usize {
    let before = map.len();
    map.retain(|e, _| alive(*e));
    gc_pages_pruned(before as u32, map.len() as u32).unwrap() as usize
}
impl<V: Data + Copy + 'static> EntityMap<V> {
    pub fn prune_dead(&mut self, world: &crate::Read<'_>) -> usize {
        prune_dead_entities(self, |e| world.alive(e))
    }
}
#[cfg(test)]
#[path = "../tests/paged/registration.rs"]
mod registration_tests;
mod stream;
