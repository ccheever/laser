use crate::{
    FragmentArena, FragmentId, LayoutPoint, LayoutUnit,
    fragment::{Store, Within},
};
use alloc::rc::Rc;
use core::{
    cell::{Cell, OnceCell, Ref, RefCell, RefMut},
    hash::{Hash, Hasher},
};
use lists_k::*;

pub const CHUNK_SIZE: usize = 32;
pub(crate) const INLINE_LIST_CAP: usize = 4;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlacedChild {
    pub offset: LayoutPoint,
    pub fragment: FragmentId,
}
const ZERO: PlacedChild = PlacedChild {
    offset: LayoutPoint {
        x: LayoutUnit::ZERO,
        y: LayoutUnit::ZERO,
    },
    fragment: FragmentId(0),
};

// A family of lists that share chunks shares one word memory. K names an
// arena by its position in the family's arena table. The table's weak
// references keep each arena's address distinct while the family lives,
// and let a drop reach the arena K names (Rust's first-chunk arena).
#[derive(Default)]
struct Family {
    words: RefCell<Vec<u64>>,
    arenas: RefCell<Vec<Within>>,
}
type Memory = Rc<Family>;
impl Family {
    fn borrow(&self) -> Ref<'_, Vec<u64>> {
        self.words.borrow()
    }
    fn borrow_mut(&self) -> RefMut<'_, Vec<u64>> {
        self.words.borrow_mut()
    }
    fn identity(&self, store: &Store) -> u64 {
        let mut table = self.arenas.borrow_mut();
        let at = table.iter().position(|w| w.as_ptr() == Rc::as_ptr(store));
        let at = at.unwrap_or_else(|| {
            table.push(Rc::downgrade(store));
            table.len() - 1
        });
        at as u64 + 1
    }
    fn arena(&self, id: u32) -> Option<FragmentArena> {
        let at = (id as usize).checked_sub(1)?;
        let store = self.arenas.borrow().get(at)?.upgrade()?;
        Some(FragmentArena { store })
    }
}
type Handle = [u64; 2];
fn decode(d: &[u64]) -> PlacedChild {
    PlacedChild {
        offset: LayoutPoint {
            x: LayoutUnit::from_raw(d[0] as i32),
            y: LayoutUnit::from_raw((d[0] >> 32) as i32),
        },
        fragment: FragmentId(d[1] as u32),
    }
}
fn run(
    mem: &Memory,
    state: &mut Handle,
    op: u32,
    index: usize,
    arena: u64,
    item: PlacedChild,
    events: &mut [u64],
) -> u64 {
    let reply = run_raw(mem, state, op, index, arena, item, events);
    refuse(op, reply);
    reply
}
fn refuse(op: u32, reply: u64) {
    match reply >> 32 {
        2 => panic!("a child placed in a list that is not being written"),
        3 => panic!("a child placed in an arena that does not hold its list"),
        6 => panic!("a list written alone"),
        4 if op != 9 => panic!("a child"),
        _ => {}
    }
}
fn run_raw(
    mem: &Memory,
    state: &mut Handle,
    op: u32,
    index: usize,
    arena: u64,
    item: PlacedChild,
    events: &mut [u64],
) -> u64 {
    let mut a = mem.borrow_mut();
    loop {
        let reply = la_lists_child_call(
            &mut a,
            state,
            op,
            cfg!(debug_assertions).into(),
            index as u64,
            arena,
            item.offset.x.raw(),
            item.offset.y.raw(),
            item.fragment.0,
            events,
        )
        .unwrap();
        match reply >> 32 {
            1 => {
                // A K slice holds at most u32::MAX words; refuse only past it.
                let cap = lists_k::abi_trace::grow(a.len(), (a.len().max(64) * 2).min(u32::MAX as usize));
                assert!(cap > a.len() && cap <= u32::MAX as usize, "child list exhausted");
                a.resize(cap, 0);
            }
            _ => return reply,
        }
    }
}
fn apply(mem: &Memory, arena: &FragmentArena, events: &[u64]) {
    for &e in events {
        let id = e as u32;
        match e >> 32 {
            1 => arena.retain(FragmentId(id)),
            2 => arena.release(FragmentId(id)),
            3 => arena.disown(Chunk::new(mem, id, true, true)),
            _ => unreachable!(),
        }
    }
}

// K's bounds panics carry their two numbers in the event words after the
// reported events.
fn bounds(status: u64, d: &[u64]) -> ! {
    match status {
        7 | 8 => panic!("index out of bounds: the len is {} but the index is {}", d[0], d[1]),
        10 => panic!("range end index {} out of range for slice of length {}", d[0], d[1]),
        11 => panic!("range start index {} out of range for slice of length {}", d[0], d[1]),
        12 => panic!("attempt to subtract with overflow"),
        _ => unreachable!(),
    }
}

// Rust loans require stable addresses. The typed projection is disposable
// and holds the stored children in iteration order; K maps each index to
// its position there. IndexMut returns a loan whose write is imported on
// the next access.
pub struct ChildList {
    mem: Memory,
    state: Handle,
    view: OnceCell<Vec<PlacedChild>>,
    dirty: Cell<Option<(usize, usize)>>,
}
impl ChildList {
    fn wrap(mem: Memory, state: Handle) -> Self {
        Self {
            mem,
            state,
            view: OnceCell::new(),
            dirty: Cell::new(None),
        }
    }
    fn flush(&self) {
        if let Some((i, k)) = self.dirty.take() {
            let item = self.view.get().unwrap()[k];
            let reply = run(&self.mem, &mut self.state.clone(), 14, i, 0, item, &mut [0; 2]);
            assert_eq!(reply, k as u64);
        }
    }
    fn read(&self, op: u32, i: usize, dst: &mut [u64]) -> usize {
        self.flush();
        la_lists_children_view(&self.mem.borrow(), &self.state, i as u64, op, dst).unwrap() as usize
    }
    fn values(&self) -> &[PlacedChild] {
        self.flush();
        self.view.get_or_init(|| {
            let mut d = vec![0; 2 * self.len()];
            let n = self.read(0, 0, &mut d);
            d[..2 * n].chunks_exact(2).map(decode).collect()
        })
    }
    fn edit(&mut self, op: u32, i: usize, arena: &FragmentArena, item: PlacedChild) {
        self.flush();
        let mut events = vec![
            0;
            if op == 2 || op == 3 {
                66
            } else {
                self.len() * 3 + 4
            }
        ];
        // A refusal can follow K's own edits (Rust marks a directory held
        // before it finds the directory shared), so publish them first.
        let reply = run_raw(
            &self.mem,
            &mut self.state,
            op,
            i,
            self.mem.identity(&arena.store),
            item,
            &mut events,
        );
        let n = reply as u32 as usize;
        apply(&self.mem, arena, &events[..n]);
        refuse(op, reply);
        match reply >> 32 {
            0 => {}
            9 => panic!("a child's chunk"),
            status => bounds(status, &events[n..]),
        }
        if op == 2 || op == 3 {
            if self.view.get().is_some() {
                let mut d = [0; 2];
                assert_ne!(self.read(6, self.len() - 1, &mut d), 0);
                self.view.get_mut().unwrap().push(decode(&d));
            }
        } else {
            self.view.take();
        }
    }
    pub fn with_hint(n: usize) -> Self {
        let mem = Memory::default();
        let mut state = [0; 2];
        run(
            &mem,
            &mut state,
            1,
            n,
            0,
            ZERO,
            &mut [],
        );
        Self::wrap(mem, state)
    }
    pub fn len(&self) -> usize {
        self.state[1] as usize
    }
    pub fn is_empty(&self) -> bool {
        self.read(7, 0, &mut []) != 0
    }
    pub fn get(&self, i: usize) -> Option<&PlacedChild> {
        let mut d = [0; 2];
        let k = self.read(6, i, &mut d);
        if k == 0 {
            return None;
        }
        let v = &self.values()[k - 1];
        assert_eq!(*v, decode(&d));
        Some(v)
    }
    pub fn iter(&self) -> ChildIter<'_> {
        ChildIter(self.values().iter())
    }
    pub(crate) fn inline_slice(&self) -> Option<&[PlacedChild]> {
        (self.read(2, 0, &mut []) != 0).then(|| self.values())
    }
    pub(crate) fn single_slice(&self) -> Option<&[PlacedChild]> {
        (self.read(3, 0, &mut []) != 0).then(|| self.values())
    }
    pub(crate) fn chunk_slice(&self, i: usize) -> &[PlacedChild] {
        let n = self.read(4, i, &mut []);
        if n == 0 {
            return &[];
        }
        let start = self.read(10, i, &mut []);
        &self.values()[start..start + n]
    }
    pub fn chunk_ptr_eq(&self, b: &Self, i: usize) -> bool {
        Rc::ptr_eq(&self.mem, &b.mem)
            && la_lists_chunk_same(&self.mem.borrow(), &self.state, &b.state, i as u64).unwrap()
    }
    pub fn replace(&mut self, a: &FragmentArena, i: usize, v: PlacedChild) {
        self.edit(4, i, a, v)
    }
    pub fn shift_y_from(&mut self, a: &FragmentArena, i: usize, dy: LayoutUnit) {
        let mut v = ZERO;
        v.offset.y = dy;
        self.edit(5, i, a, v)
    }
    pub fn push(&mut self, a: &FragmentArena, v: PlacedChild) {
        self.edit(2, 0, a, v)
    }
    pub fn push_retained(&mut self, a: &FragmentArena, v: PlacedChild) {
        self.edit(3, 0, a, v)
    }
    pub(crate) fn hold(&mut self, a: &FragmentArena) {
        self.edit(6, 0, a, ZERO)
    }
    pub(crate) fn give(&mut self) {
        self.flush();
        run(&self.mem, &mut self.state, 7, 0, 0, ZERO, &mut []);
    }
    pub fn clone_prefix(&self, a: &FragmentArena, len: usize) -> Self {
        self.prefix(a, len)
    }
    pub(crate) fn prefix(&self, a: &FragmentArena, len: usize) -> Self {
        self.flush();
        let mut state = self.state;
        let mut events = vec![0; self.len() * 3 + 4];
        let reply = run(
            &self.mem,
            &mut state,
            9,
            len,
            self.mem.identity(&a.store),
            ZERO,
            &mut events,
        );
        let status = reply >> 32;
        if status == 10 {
            bounds(status, &events);
        }
        apply(&self.mem, a, &events[..reply as u32 as usize]);
        let other = Self::wrap(self.mem.clone(), state);
        if status == 4 {
            // Rust unwinds through the held partial list.
            drop(other);
            panic!("a child");
        }
        other
    }
    pub(crate) fn chunks(&self) -> impl Iterator<Item = Rc<Chunk>> + '_ {
        (0..).map_while(|i| {
            let p = self.read(5, i, &mut []) as u32;
            (p != 0).then(|| Chunk::new(&self.mem, p, false, false))
        })
    }
    pub(crate) fn released(&self) -> Released {
        self.flush();
        let mut state = self.state;
        run(&self.mem, &mut state, 8, 0, 0, ZERO, &mut []);
        Released {
            mem: self.mem.clone(),
            state,
        }
    }
}
impl Default for ChildList {
    fn default() -> Self {
        Self::with_hint(0)
    }
}
impl Clone for ChildList {
    fn clone(&self) -> Self {
        self.flush();
        let mut state = self.state;
        run(&self.mem, &mut state, 8, 0, 0, ZERO, &mut []);
        Self::wrap(self.mem.clone(), state)
    }
}
impl Drop for ChildList {
    fn drop(&mut self) {
        self.flush();
        // K names the arena a writer drops into; 0 when there is none.
        let id = la_lists_children_view(&self.mem.borrow(), &self.state, 0, 11, &mut []).unwrap();
        let arena = self.mem.arena(id);
        let mut events = [0; 4];
        let result = run(
            &self.mem,
            &mut self.state,
            10,
            0,
            if arena.is_some() { id.into() } else { 0 },
            ZERO,
            &mut events,
        );
        if let Some(a) = arena {
            if result >> 32 == 5 {
                a.retire_children(Released {
                    mem: self.mem.clone(),
                    state: self.state,
                });
            } else {
                apply(&self.mem, &a, &events[..result as usize]);
            }
        }
    }
}
impl PartialEq for ChildList {
    fn eq(&self, b: &Self) -> bool {
        self.flush();
        b.flush();
        la_lists_children_same(&self.mem.borrow(), &self.state, &b.mem.borrow(), &b.state).unwrap()
    }
}
impl Eq for ChildList {}
impl Hash for ChildList {
    fn hash<H: Hasher>(&self, h: &mut H) {
        let mut words = vec![0; 2 + self.len() * 4];
        let n = self.read(1, 0, &mut words);
        assert!(n > 0);
        for &w in &words[..n] {
            match w >> 32 {
                0 => h.write_u32(w as u32),
                1 => h.write_usize(w as u32 as usize),
                2 => h.write_i32(w as i32),
                _ => unreachable!(),
            }
        }
    }
}
impl core::fmt::Debug for ChildList {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.flush();
        let (flags, mut bytes) = crate::debug_sink(f);
        let stored = self.values().len();
        for i in 0..=stored {
            let n =
                la_lists_child_debug(&self.mem.borrow(), &self.state, i as u32, flags, &mut bytes)
                    .unwrap();
            assert_ne!(n, 0);
            f.write_str(core::str::from_utf8(&bytes[..n as usize]).unwrap())?;
        }
        Ok(())
    }
}
pub struct ChildIter<'a>(core::slice::Iter<'a, PlacedChild>);
impl<'a> Iterator for ChildIter<'a> {
    type Item = &'a PlacedChild;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}
impl FromIterator<PlacedChild> for ChildList {
    fn from_iter<T: IntoIterator<Item = PlacedChild>>(items: T) -> Self {
        let mut list = Self::default();
        for v in items {
            run(&list.mem, &mut list.state, 13, 0, 0, v, &mut []);
        }
        list
    }
}
impl From<Vec<PlacedChild>> for ChildList {
    fn from(v: Vec<PlacedChild>) -> Self {
        let count = u32::try_from(v.len()).expect("child list exhausted");
        let mut words =
            Vec::with_capacity(count.checked_mul(2).expect("child list exhausted") as usize);
        for item in v {
            words.extend([
                u64::from(item.offset.x.raw() as u32)
                    | (u64::from(item.offset.y.raw() as u32) << 32),
                u64::from(item.fragment.0),
            ]);
        }
        let mut list = Self::default();
        loop {
            let mut a = list.mem.borrow_mut();
            if la_lists_from_vec(&mut a, &mut list.state, &words).unwrap() {
                break;
            }
            let cap = lists_k::abi_trace::grow(a.len(), (a.len().max(64) * 2).min(u32::MAX as usize));
            assert!(cap > a.len() && u32::try_from(cap).is_ok(), "child list exhausted");
            a.resize(cap, 0);
        }
        list
    }
}
impl<'a> Extend<(&'a FragmentArena, PlacedChild)> for ChildList {
    fn extend<T: IntoIterator<Item = (&'a FragmentArena, PlacedChild)>>(&mut self, v: T) {
        for (a, x) in v {
            self.push(a, x)
        }
    }
}
impl core::ops::Index<usize> for ChildList {
    type Output = LayoutPoint;
    fn index(&self, i: usize) -> &LayoutPoint {
        let mut d = [0; 2];
        let k = self.read(8, i, &mut d);
        assert!(k != 0, "a child");
        let v = &self.values()[k - 1].offset;
        assert_eq!((v.x.raw(), v.y.raw()), (d[0] as i32, d[1] as i32));
        v
    }
}
impl core::ops::IndexMut<usize> for ChildList {
    fn index_mut(&mut self, i: usize) -> &mut LayoutPoint {
        self.flush();
        let mut d = [0; 2];
        let reply = run(&self.mem, &mut self.state, 16, i, 0, ZERO, &mut d);
        if reply >> 32 != 0 {
            bounds(reply >> 32, &d);
        }
        let k = reply as u32 as usize;
        self.values();
        self.dirty.set(Some((i, k)));
        &mut self.view.get_mut().unwrap()[k].offset
    }
}

pub(crate) struct Chunk {
    mem: Memory,
    slot: u32,
    pin: bool,
    detached: bool,
    view: Vec<PlacedChild>,
}
impl Chunk {
    fn new(mem: &Memory, slot: u32, pin: bool, detached: bool) -> Rc<Self> {
        let mut d = [0; 64];
        let n = la_lists_chunk(&mut mem.borrow_mut(), slot, 0, 0, &mut d).unwrap() as usize;
        Rc::new(Self {
            mem: mem.clone(),
            slot,
            pin,
            detached,
            view: d[..2 * n].chunks_exact(2).map(decode).collect(),
        })
    }
    pub(crate) fn as_ptr(&self) -> (usize, u32) {
        (Rc::as_ptr(&self.mem) as usize, self.slot)
    }
    pub(crate) fn retain(&self, store: &crate::fragment::Store) -> bool {
        let id = self.mem.identity(store);
        la_lists_chunk(&mut self.mem.borrow_mut(), self.slot, 3, id, &mut [])
        .unwrap()
            != 0
    }
    pub(crate) fn release(&self) -> bool {
        if self.detached {
            return true;
        }
        let op = if cfg!(debug_assertions) { 4 } else { 1 };
        match la_lists_chunk(&mut self.mem.borrow_mut(), self.slot, op, 0, &mut []).unwrap() {
            2 => panic!("attempt to subtract with overflow"),
            n => n != 0,
        }
    }
}
impl core::ops::Deref for Chunk {
    type Target = [PlacedChild];
    fn deref(&self) -> &Self::Target {
        &self.view
    }
}
impl Drop for Chunk {
    fn drop(&mut self) {
        if self.pin {
            la_lists_chunk(&mut self.mem.borrow_mut(), self.slot, 2, 0, &mut []).unwrap();
        }
    }
}
pub(crate) struct Released {
    mem: Memory,
    state: Handle,
}
impl Released {
    pub(crate) fn is_empty(&self) -> bool {
        la_lists_children_view(&self.mem.borrow(), &self.state, 0, 9, &mut []).unwrap() != 0
    }
    pub(crate) fn take_last_chunk(&mut self) -> Option<Rc<Chunk>> {
        let mut d = [0; 2];
        let reply = run(&self.mem, &mut self.state, 12, 0, 0, ZERO, &mut d);
        if reply >> 32 != 0 {
            bounds(reply >> 32, &d);
        }
        let p = reply as u32;
        (p != 0).then(|| Chunk::new(&self.mem, p, true, false))
    }
    pub(crate) fn take_directory(mut self) -> Option<Vec<Rc<Chunk>>> {
        let status = run(&self.mem, &mut self.state, 15, 0, 0, ZERO, &mut []);
        match status {
            0 => Some(Vec::new()),
            1 => None,
            2 => {
                let mut pins = Vec::new();
                loop {
                    let p = run(&self.mem, &mut self.state, 17, 0, 0, ZERO, &mut []) as u32;
                    if p == 0 {
                        break;
                    }
                    pins.push(Chunk::new(&self.mem, p, true, false));
                }
                pins.reverse();
                Some(pins)
            }
            _ => unreachable!(),
        }
    }
}
impl Drop for Released {
    fn drop(&mut self) {
        run(&self.mem, &mut self.state, 11, 0, 0, ZERO, &mut []);
    }
}
