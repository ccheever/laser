use alloc::rc::{Rc, Weak};
use core::cell::RefCell;
use text_k as k;
type Loan = Rc<RefCell<Vec<u32>>>;

fn glyph_input(g: &LineGlyph) -> [u32; 12] {
    [
        g.glyph.id,
        g.glyph.advance.to_bits(),
        g.glyph.x_offset.to_bits(),
        g.glyph.y_offset.to_bits(),
        g.glyph.cluster,
        g.face,
        g.source.start as u32,
        g.source.end as u32,
        g.position.x.raw() as _,
        g.position.y.raw() as _,
        (g.source.start >> 32) as u32,
        (g.source.end >> 32) as u32,
    ]
}
fn bounds(r: &LineRecord) -> LayoutRect {
    let v = [
        r.origin.x.raw() as u32,
        r.origin.y.raw() as _,
        r.height.raw() as _,
        r.used.raw() as _,
    ];
    let mut dst = [0; 4];
    assert!(k::la_text_line_value(0, &v, &mut dst).unwrap());
    let [x, y, width, height] = dst.map(|x| LayoutUnit::from_raw(x as i32));
    LayoutRect {
        x,
        y,
        width,
        height,
    }
}

#[derive(Clone)]
pub struct LinesHash([u32; 8]);
impl Default for LinesHash {
    fn default() -> Self {
        let mut h = Self([0; 8]);
        k::la_text_hash(0, &mut h.0, &[]).unwrap();
        h
    }
}
impl LinesHash {
    pub fn of(records: &[LineRecord]) -> Self {
        let mut h = Self::default();
        h.0[5] = records.len().try_into().unwrap();
        k::la_text_hash(1, &mut h.0, &crate::pack::pack(records)).unwrap();
        h
    }
    fn add(&mut self, op: u32, r: &LineRecord, left: &mut usize) -> bool {
        // A packed record contains fewer parts than words. Limit this loan
        // to its word count and keep the unused usize credit with the caller.
        let data = crate::pack::pack(core::slice::from_ref(r));
        let limit = u32::try_from((*left).min(data.len())).unwrap();
        self.0[5] = limit;
        k::la_text_hash(op, &mut self.0, &data).unwrap();
        assert_ne!(self.0[6], 2, "glyph cursor past record");
        assert_ne!(self.0[6], 3, "line count exceeds K range");
        *left -= (limit - self.0[5]) as usize;
        self.0[6] != 0
    }
    pub fn add_glyphs(&mut self, r: &LineRecord, left: &mut usize) {
        self.add(2, r, left);
    }
    pub fn add_part(&mut self, r: &LineRecord, left: &mut usize) -> bool {
        self.add(3, r, left)
    }
    pub fn lines(&self) -> usize {
        k::la_text_hash(5, &mut self.0.clone(), &[])
            .unwrap()
            .try_into()
            .unwrap()
    }
    pub fn is_empty(&self) -> bool {
        let mut state = self.0;
        k::la_text_hash(4, &mut state, &[]).unwrap();
        state[7] != 0
    }
    pub fn finish(&self) -> u64 {
        k::la_text_hash(4, &mut self.0.clone(), &[]).unwrap()
    }
}

pub struct LineIntern {
    records: Option<Vec<LineRecord>>,
    hash: u64,
    supplied: bool,
    within: Option<crate::fragment::Within>,
    loan: Weak<RefCell<Vec<u32>>>,
    state: [u32; 22],
}
impl LineIntern {
    pub fn new(records: Vec<LineRecord>, hash: &LinesHash) -> Self {
        if cfg!(debug_assertions) {
            let mut proof = hash.0;
            proof[5] = records.len().try_into().unwrap();
            assert_ne!(
                k::la_text_hash(6, &mut proof, &crate::pack::pack(&records)).unwrap(),
                0,
                "line hash mismatch"
            );
        }
        let mut job = Self::of(records);
        job.hash = hash.finish();
        job.supplied = true;
        job
    }
    pub fn of(records: Vec<LineRecord>) -> Self {
        let mut state = [0; 22];
        assert_eq!(
            k::la_text_line_op(8, 0, &mut [], &mut [], &mut state).unwrap(),
            1
        );
        Self {
            records: Some(records),
            hash: 0,
            supplied: false,
            within: None,
            loan: Weak::new(),
            state,
        }
    }
    pub(crate) fn began_in(&mut self, arena: &crate::fragment::Store) -> bool {
        let old = self
            .within
            .get_or_insert_with(|| Rc::downgrade(arena))
            .as_ptr() as usize as u64;
        let new = Rc::as_ptr(arena) as usize as u64;
        k::la_text_line_value(
            3,
            &[1, old as _, (old >> 32) as _, new as _, (new >> 32) as _],
            &mut [],
        )
        .unwrap()
    }
    pub fn into_records(mut self) -> Option<Vec<LineRecord>> {
        self.take_records()
    }
    pub(crate) fn take_records(&mut self) -> Option<Vec<LineRecord>> {
        if let Some(loan) = self.loan.upgrade() {
            let mut store = loan.borrow_mut();
            let p = k::la_text_line_op(5, 0, &mut [], &mut store, &mut self.state).unwrap();
            retire_transport(&mut store, p);
        }
        if !k::la_text_line_value(5, &[u32::from(self.records.is_some())], &mut []).unwrap() {
            return None;
        }
        self.records.take()
    }
}
impl Drop for LineIntern {
    fn drop(&mut self) {
        let began = self.within.as_ref().and_then(Weak::upgrade);
        if let Some((records, store)) = self.take_records().zip(began) {
            crate::FragmentArena { store }.retire_values(records);
        }
    }
}

// Rust's graph drains the original Vec through Steps. Retire the separate
// ABI representation here so it cannot enqueue a second graph release.
fn retire_transport(store: &mut [u32], p: u32) {
    assert_ne!(p, u32::MAX, "invalid retirement offset");
    if p != 0 {
        while k::la_text_line_op(4, p, &mut [], store, &mut []).unwrap() == 0 {}
    }
}

#[derive(Default)]
pub(crate) struct InternedLines {
    tree: Vec<u32>,
    store: Loan,
    views: crate::no_std_collections::HashMap<u32, Rc<Vec<LineRecord>>>,
}
impl crate::pages::PageKey for LinesId {
    fn slot(&self) -> u128 {
        u128::from(k::la_text_defaults(6, self.0.into(), 0).unwrap())
    }
}
impl LineTable for InternedLines {
    fn poll(&mut self, job: &mut LineIntern, budget: &mut Budget) -> Option<LinesId> {
        let mut store = self.store.borrow_mut();
        if job.state[0] == 0 && job.records.is_some() {
            let rows = job.records.as_ref().expect("finished line lookup");
            let data = crate::pack::pack(rows);
            let n = rows.len().try_into().unwrap();
            if !k::la_text_offer(&mut store, &data, n, job.hash, job.supplied, &mut job.state)
                .unwrap()
            {
                let size = (store.first().copied().unwrap_or(1).max(1) as usize + data.len() + 7)
                    .max(store.len().saturating_mul(2).min(u32::MAX as usize));
                u32::try_from(size).expect("line store exceeds K capacity");
                store.resize(size, 0);
                assert!(
                    k::la_text_offer(&mut store, &data, n, job.hash, job.supplied, &mut job.state)
                        .unwrap()
                );
            }
            job.loan = Rc::downgrade(&self.store);
        }
        let capacity = self.views.len() * 18 + 23;
        if self.tree.len() < capacity {
            u32::try_from(capacity).expect("line index exceeds K capacity");
            self.tree.resize(capacity, 0);
        }
        job.state[19] = budget.remaining;
        job.state[20] = budget.spent;
        let arena = Rc::as_ptr(&self.store) as usize as u64;
        let status = k::la_text_poll(&mut self.tree, &mut store, &mut job.state, arena).unwrap();
        budget.remaining = job.state[19];
        budget.spent = job.state[20];
        let id = job.state[21];
        match status {
            0 => return None,
            1 => {
                self.views.insert(id, Rc::new(job.records.take().unwrap()));
            }
            2 => (),
            3 => panic!("wrong line arena"),
            4 => panic!("finished line lookup"),
            6 => panic!("line table exhausted"),
            _ => panic!("line poll failure {status}"),
        }
        Some(LinesId(id))
    }
    fn records(&self, id: u32) -> Option<Rc<Vec<LineRecord>>> {
        if !k::la_text_records(id, &self.tree, &self.store.borrow()).unwrap() {
            return None;
        }
        Some(self.views[&id].clone())
    }
    fn retain(&mut self, id: u32) {
        assert_eq!(
            k::la_text_line_op(2, id, &mut self.tree, &mut self.store.borrow_mut(), &mut [])
                .unwrap(),
            1,
            "unknown lines"
        );
    }
    fn release(&mut self, id: u32) -> Option<Box<dyn crate::fragment::Steps>> {
        let mut store = self.store.borrow_mut();
        // Rc readers retain their own Rust view. Hold the corresponding
        // K loan through unlink, then hand the remaining lifetime to Rc.
        let reader = if self.views.get(&id).is_some_and(|v| Rc::strong_count(v) > 1) {
            k::la_text_line_op(6, id, &mut self.tree, &mut store, &mut []).unwrap()
        } else {
            0
        };
        let p = k::la_text_line_op(3, id, &mut self.tree, &mut store, &mut []).unwrap();
        assert_ne!(p, u32::MAX, "unknown lines");
        if reader != 0 {
            assert_eq!(
                k::la_text_line_op(7, reader, &mut self.tree, &mut store, &mut []).unwrap(),
                1
            );
        }
        retire_transport(&mut store, p);
        if k::la_text_line_op(1, id, &mut self.tree, &mut store, &mut []).unwrap() != 0 {
            return None;
        }
        let records = Rc::try_unwrap(self.views.remove(&id)?).ok()?;
        crate::fragment::steps_of(records.into_iter())
    }
}

// TypeId has no stable integer representation. Intern the opaque handles,
// then let K choose presence, installation, match and close. Rust performs
// only the checked borrow and callback for a selected host object.
#[derive(Default)]
struct CacheHost {
    state: [u64; 2],
    types: Vec<core::any::TypeId>,
    object: Option<Box<dyn InlineCacheTable>>,
}

fn token(types: &mut Vec<core::any::TypeId>, id: core::any::TypeId) -> u64 {
    if let Some(i) = types.iter().position(|&x| x == id) {
        return i as u64;
    }
    types.push(id);
    (types.len() - 1) as u64
}

impl CacheHost {
    fn present(&mut self) -> bool {
        k::la_text_cache(0, &mut self.state, 0, 0).unwrap()
    }
    fn project<T: InlineCacheTable>(&mut self) -> Option<&mut T> {
        let any = self.object.as_mut().unwrap().as_any_mut();
        let kind = token(&mut self.types, (*any).type_id());
        let target = token(&mut self.types, core::any::TypeId::of::<T>());
        if !k::la_text_cache(2, &mut self.state, kind, target).unwrap() {
            return None;
        }
        Some(any.downcast_mut::<T>().expect("invalid type token"))
    }
}

#[derive(Default)]
pub struct InlineCacheSlot(RefCell<CacheHost>);

impl InlineCacheSlot {
    pub fn with_if_present<T: InlineCacheTable, R>(
        &self,
        f: impl FnOnce(&mut T) -> R,
    ) -> Option<R> {
        let mut slot = self.0.borrow_mut();
        if !slot.present() {
            return None;
        }
        slot.project::<T>().map(f)
    }
    pub fn with_or_init<T: InlineCacheTable, R>(
        &self,
        init: impl FnOnce() -> T,
        f: impl FnOnce(&mut T) -> R,
    ) -> R {
        let mut slot = self.0.borrow_mut();
        if !slot.present() {
            let obj = Box::new(init());
            let kind = token(&mut slot.types, core::any::TypeId::of::<T>());
            assert!(k::la_text_cache(1, &mut slot.state, kind, 0).unwrap());
            slot.object = Some(obj);
        }
        f(slot
            .project::<T>()
            .expect("mismatched inline cache table type"))
    }
    pub(crate) fn close(&mut self, arena: &FragmentArena) {
        let slot = self.0.get_mut();
        if k::la_text_cache(3, &mut slot.state, 0, 0).unwrap() {
            slot.object.take().unwrap().close(arena);
        }
    }
}

// Forward the typed writes selected by K to the caller's Hasher.
fn hash_glyph<H: Hasher>(glyph: &LineGlyph, h: &mut H) {
    let mut stream = [0; 19];
    assert!(k::la_text_line_value(6, &glyph_input(glyph), &mut stream).unwrap());
    let mut words = stream[..13].iter().copied();
    let mut len = 0;
    for tag in &stream[13..] {
        match tag {
            0 => {
                len = words.next().unwrap() as usize;
                h.write_usize(len);
            }
            1 => {
                let mut bytes = [0; 24];
                for out in bytes[..4 * len].chunks_exact_mut(4) {
                    out.copy_from_slice(&words.next().unwrap().to_ne_bytes());
                }
                h.write(&bytes[..4 * len]);
            }
            2 => {
                let lo = words.next().unwrap() as usize;
                let hi = words.next().unwrap() as usize;
                h.write_usize(lo | (hi << 32));
            }
            3 => h.write_i32(words.next().unwrap() as i32),
            _ => unreachable!(),
        }
    }
    assert!(words.next().is_none());
}
