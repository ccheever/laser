use alloc::rc::{Rc, Weak};
use core::cell::RefCell;
use text_k as k;
type Loan = Rc<RefCell<Vec<u32>>>;

fn glyph_input(g: &LineGlyph) -> [u32; 10] {
    [
        g.glyph.id,
        g.glyph.advance.to_bits(),
        g.glyph.x_offset.to_bits(),
        g.glyph.y_offset.to_bits(),
        g.glyph.cluster,
        g.face,
        g.source.start as _,
        g.source.end as _,
        g.position.x.raw() as _,
        g.position.y.raw() as _,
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
        let limit = (*left).min(u32::MAX as usize) as u32;
        self.0[5] = limit;
        k::la_text_hash(
            op,
            &mut self.0,
            &crate::pack::pack(core::slice::from_ref(r)),
        )
        .unwrap();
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
        self.0[2] as usize
    }
    pub fn is_empty(&self) -> bool {
        self.0[7] != 0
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
        debug_assert_eq!(hash.finish(), LinesHash::of(&records).finish());
        let mut job = Self::of(records);
        job.hash = hash.finish();
        job.supplied = true;
        job
    }
    pub fn of(records: Vec<LineRecord>) -> Self {
        Self {
            records: Some(records),
            hash: 0,
            supplied: false,
            within: None,
            loan: Weak::new(),
            state: [0; 22],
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
        if job.state[0] == 0 {
            let rows = job.records.as_ref().expect("finished line lookup");
            let data = crate::pack::pack(rows);
            let n = rows.len().try_into().unwrap();
            if !k::la_text_offer(&mut store, &data, n, job.hash, job.supplied, &mut job.state)
                .unwrap()
            {
                let size = store.len() + data.len() + 8;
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
            _ => panic!("line poll failure {status}"),
        }
        Some(LinesId(id))
    }
    fn records(&self, id: u32) -> Option<Rc<Vec<LineRecord>>> {
        if k::la_text_line_op(
            1,
            id,
            &mut self.tree.clone(),
            &mut self.store.borrow_mut(),
            &mut [],
        )
        .unwrap()
            == 0
        {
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
        let p = k::la_text_line_op(3, id, &mut self.tree, &mut store, &mut []).unwrap();
        assert_ne!(p, u32::MAX, "unknown lines");
        retire_transport(&mut store, p);
        if k::la_text_line_op(1, id, &mut self.tree, &mut store, &mut []).unwrap() != 0 {
            return None;
        }
        let records = Rc::try_unwrap(self.views.remove(&id)?).ok()?;
        crate::fragment::steps_of(records.into_iter())
    }
}
