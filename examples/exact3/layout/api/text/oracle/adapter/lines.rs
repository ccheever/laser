use alloc::rc::{Rc, Weak};
use core::cell::RefCell;
use k::owned::host::Session;
use text_k as k;
type Loan = Rc<RefCell<Session>>;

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
        let data = crate::pack::pack(core::slice::from_ref(r));
        *left = k::la_text_credit(op, &mut self.0, &data, *left as u64).unwrap() as usize;
        assert_ne!(self.0[6], 2, "glyph cursor past record");
        assert_ne!(self.0[6], 3, "line count exceeds K range");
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
    loan: Weak<RefCell<Session>>,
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
            assert_eq!(store.finish(0, 5, 0, 0, &mut self.state).unwrap(), 1);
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

pub(crate) struct InternedLines {
    store: Loan,
    // These are the typed Rc values required by LineTable. K's radix
    // leaf chooses the slot and determines when it can be reused.
    views: Vec<Option<Rc<Vec<LineRecord>>>>,
}
impl Default for InternedLines {
    fn default() -> Self {
        let mut table = Session::new(1).unwrap();
        table.create(0).unwrap();
        Self {
            store: Rc::new(RefCell::new(table)),
            views: Vec::new(),
        }
    }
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
            assert!(
                store
                    .offer(0, &data, n, job.hash, job.supplied, &mut job.state)
                    .unwrap()
            );
            job.loan = Rc::downgrade(&self.store);
        }
        job.state[19] = budget.remaining;
        job.state[20] = budget.spent;
        let arena = Rc::as_ptr(&self.store) as usize as u64;
        let status = store.poll(0, &mut job.state, arena).unwrap();
        budget.remaining = job.state[19];
        budget.spent = job.state[20];
        let id = job.state[21];
        match status {
            0 => return None,
            1 => {
                let slot = store.records(0, id).unwrap() as usize;
                assert_ne!(slot, 0);
                if self.views.len() <= slot {
                    self.views.resize_with(slot + 1, || None);
                }
                assert!(
                    self.views[slot]
                        .replace(Rc::new(job.records.take().unwrap()))
                        .is_none()
                );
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
        let slot = self.store.borrow_mut().records(0, id).unwrap() as usize;
        self.views.get(slot)?.clone()
    }
    fn retain(&mut self, id: u32) {
        assert_eq!(
            self.store.borrow_mut().line_op(0, 2, id, &mut []).unwrap(),
            1,
            "unknown lines"
        );
    }
    fn release(&mut self, id: u32) -> Option<Box<dyn crate::fragment::Steps>> {
        let mut store = self.store.borrow_mut();
        let slot = store.records(0, id).unwrap() as usize;
        let refs = self
            .views
            .get(slot)
            .and_then(Option::as_ref)
            .map_or(0, |v| Rc::strong_count(v) as u64);
        match store.finish(0, 3, id, refs, &mut []).unwrap() {
            0 => None,
            1 => {
                let records = Rc::try_unwrap(self.views[slot].take()?).ok()?;
                crate::fragment::steps_of(records.into_iter())
            }
            2 => {
                self.views[slot].take();
                None
            }
            _ => panic!("unknown lines"),
        }
    }
}

// A projection may change between calls. Give K the result of the
// checked host downcast for this borrow only, without retaining TypeIds.
struct CacheHost {
    service: Session,
    object: Option<Box<dyn InlineCacheTable>>,
}

impl Default for CacheHost {
    fn default() -> Self {
        let mut service = Session::new(1).unwrap();
        service.create(0).unwrap();
        Self {
            service,
            object: None,
        }
    }
}
impl CacheHost {
    fn present(&mut self) -> bool {
        self.service.cache(0, 0, 0, 0).unwrap()
    }
    fn project<T: InlineCacheTable>(&mut self) -> Option<&mut T> {
        let any = self.object.as_mut().unwrap().as_any_mut();
        let projected = any.downcast_mut::<T>();
        if !self
            .service
            .cache(0, 2, u64::from(projected.is_some()), 1)
            .unwrap()
        {
            return None;
        }
        Some(projected.expect("invalid projection"))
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
            assert!(slot.service.cache(0, 1, 1, 0).unwrap());
            slot.object = Some(obj);
        }
        f(slot
            .project::<T>()
            .expect("mismatched inline cache table type"))
    }
    pub(crate) fn close(&mut self, arena: &FragmentArena) {
        let slot = self.0.get_mut();
        if slot.service.cache(0, 3, 0, 0).unwrap() {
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

impl PartialEq for LineRecord {
    fn eq(&self, other: &Self) -> bool {
        k::la_text_equal(
            &crate::pack::pack(core::slice::from_ref(self)),
            &crate::pack::pack(core::slice::from_ref(other)),
        )
        .unwrap()
    }
}

impl PartialEq for LineAtomic {
    fn eq(&self, other: &Self) -> bool {
        let words = |x: &Self| {
            [
                x.source.start as u32,
                (x.source.start >> 32) as u32,
                x.source.end as u32,
                (x.source.end >> 32) as u32,
                x.node.index,
                x.node.generation,
                x.bounds.x.raw() as _,
                x.bounds.y.raw() as _,
                x.bounds.width.raw() as _,
                x.bounds.height.raw() as _,
            ]
        };
        k::la_text_equal(&words(self), &words(other)).unwrap()
    }
}

impl PartialEq for LineSelectionExtension {
    fn eq(&self, other: &Self) -> bool {
        let words = |x: &Self| {
            [
                x.source.start as u32,
                (x.source.start >> 32) as u32,
                x.source.end as u32,
                (x.source.end >> 32) as u32,
                x.advance.raw() as _,
            ]
        };
        k::la_text_equal(&words(self), &words(other)).unwrap()
    }
}

impl PartialEq for LineTextRange {
    fn eq(&self, other: &Self) -> bool {
        let words = |x: &Self| {
            [
                x.source.start as u32,
                (x.source.start >> 32) as u32,
                x.source.end as u32,
                (x.source.end >> 32) as u32,
                x.character as u32,
                x.position.x.raw() as _,
                x.position.y.raw() as _,
                x.width.raw() as _,
            ]
        };
        k::la_text_equal(&words(self), &words(other)).unwrap()
    }
}
