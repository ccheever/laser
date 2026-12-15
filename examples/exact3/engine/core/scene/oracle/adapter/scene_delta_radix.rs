//! The directories' K page table: the table shared by directories that share
//! pages, the references K holds to rows in Rust's pools, and the directory
//! of one scene projection over them (scene/radix.lsrk).
use super::*;

const WIDTH: usize = 16;
const ROOT_SHIFT: u32 = 12;
const _: () = assert!(SLOT_LIMIT == 1 << (ROOT_SHIFT + 4));
/// K status codes the scene calls return.
pub(super) fn status(code: u32) -> Result<(), CoreFault> {
    match code {
        0 => Ok(()),
        10 => Err(CoreFault::OutOfBounds),
        11 => Err(CoreFault::AllocationRefused),
        16 => Err(CoreFault::IntegerOverflow),
        18 => Err(CoreFault::StaleBase),
        _ => unreachable!("K scene status {code}"),
    }
}
fn kpage_words(pages: u64) -> usize {
    core_k::core_scene_page_words(pages).unwrap() as usize
}
/// The pages an emptied table keeps, as a pool keeps 64 KiB of entries.
const KEEP_PAGES: u64 = (64 * 1024 / (19 * 8)) as u64;

/// The K page table shared by directories that share pages, the table of
/// their references to rows, and the rows those references name.
pub(super) struct Family<T> {
    pub(super) p: Vec<u64>,
    pub(super) v: Vec<u64>,
    pub(super) rows: Vec<Option<Handle<T>>>,
    #[cfg(test)]
    pub(super) refuse_page: bool,
}
pub(crate) struct KPool<T>(pub(super) alloc::rc::Rc<RefCell<Family<T>>>);
impl<T> Clone for KPool<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> Default for KPool<T> {
    fn default() -> Self {
        Self(alloc::rc::Rc::new(RefCell::new(Family {
            p: alloc::vec![0; kpage_words(0)],
            v: alloc::vec![0; core_k::core_scene_value_words(0).unwrap() as usize],
            rows: Vec::new(),
            #[cfg(test)]
            refuse_page: false,
        })))
    }
}
impl<T> KPool<T> {
    pub(super) fn page_stat(&self, word: u32) -> u64 {
        core_k::core_scene_page_stat(&self.0.borrow().p, word).unwrap()
    }
    #[cfg(debug_assertions)]
    pub(crate) fn reclaims(&self) -> u64 {
        self.page_stat(3)
    }
    #[cfg(test)]
    pub(crate) fn allocated_slots(&self) -> u32 {
        self.page_stat(2) as u32
    }
    /// Refuse the next growth of this table.
    #[cfg(test)]
    pub(crate) fn refuse_page(&self) {
        self.0.borrow_mut().refuse_page = true;
    }
    /// Hold one empty page outside any directory.
    #[cfg(test)]
    pub(crate) fn put(&self) -> Result<KPage<T>, CoreFault> {
        self.room(1)?;
        let page = core_k::core_scene_page_put(&mut self.0.borrow_mut().p).unwrap();
        if page == 0 {
            return Err(CoreFault::AllocationRefused);
        }
        Ok(KPage {
            pool: self.clone(),
            page,
        })
    }
    /// Give back what a bulk turn grew an emptied table to.
    pub fn give_back(&self) {
        let mut f = self.0.borrow_mut();
        if core_k::core_scene_give_back(&mut f.p, KEEP_PAGES).unwrap() {
            f.p = alloc::vec![0; kpage_words(0)];
        }
    }
    /// Grow the table, doubling, until `need` pages are spare. A refused growth leaves
    /// the table for K to refuse the write when it runs out.
    pub(super) fn room(&self, need: u32) -> Result<(), CoreFault> {
        let mut f = self.0.borrow_mut();
        let spare = core_k::core_scene_spare(&f.p).unwrap();
        if spare >= u64::from(need) {
            return Ok(());
        }
        #[cfg(test)]
        if core::mem::take(&mut f.refuse_page) {
            return Ok(());
        }
        let pages = ((f.p.len() - kpage_words(0)) / 19) as u64;
        let live = core_k::core_scene_page_stat(&f.p, 1).unwrap();
        let want = (pages * 2).max(live + u64::from(need)).max(16).min(u64::from(SLOT_LIMIT));
        let words = kpage_words(want);
        if words > f.p.len() {
            let extra = words - f.p.len();
            f.p.try_reserve_exact(extra)?;
            f.p.resize(words, 0);
        }
        Ok(())
    }
    /// A reference to a row for K to hold.
    pub(super) fn token(&self, row: Handle<T>) -> Result<u64, CoreFault> {
        let mut f = self.0.borrow_mut();
        let f = &mut *f;
        let next = core_k::core_scene_value_stat(&f.v, 2).unwrap();
        let free = core_k::core_scene_value_stat(&f.v, 0).unwrap();
        let tokens = (f.v.len() - core_k::core_scene_value_words(0).unwrap() as usize) as u64;
        if free == 0 && next == tokens {
            let more = tokens.max(16) as usize;
            f.v.try_reserve_exact(more)?;
            f.v.resize(f.v.len() + more, 0);
            f.rows.try_reserve_exact(more)?;
        }
        let token = core_k::core_scene_value_put(&mut f.v).unwrap();
        assert_ne!(token, 0, "K value table has room");
        let at = (token - 1) as usize;
        if at >= f.rows.len() {
            f.rows.resize_with(at + 1, || None);
        }
        f.rows[at] = Some(row);
        Ok(token)
    }
    /// Take back one row whose last reference K gave up.
    pub(super) fn reap_one(&self) -> Option<Handle<T>> {
        let mut f = self.0.borrow_mut();
        let token = core_k::core_scene_reap(&mut f.v).unwrap();
        if token == 0 {
            return None;
        }
        let row = f.rows[(token - 1) as usize].take();
        assert!(row.is_some(), "K names a held row");
        row
    }
    /// Drop every row K gave up, outside the table's borrow.
    pub(super) fn reap(&self) {
        while let Some(row) = self.reap_one() {
            drop(row);
        }
    }
    pub(super) fn release(&self, root: u64) {
        if root == 0 {
            return;
        }
        {
            let mut f = self.0.borrow_mut();
            let f = &mut *f;
            status(core_k::core_scene_release(&mut f.p, &mut f.v, root).unwrap()).expect("K root");
        }
        self.reap();
    }
}
/// A page held outside any directory.
#[cfg(test)]
pub(crate) struct KPage<T> {
    pool: KPool<T>,
    page: u64,
}
#[cfg(test)]
impl<T> Drop for KPage<T> {
    fn drop(&mut self) {
        self.pool.release(self.page);
    }
}

pub(super) struct Tree<T> {
    pub(super) pool: KPool<T>,
    pub(super) values: Pool<T>,
    #[cfg(debug_assertions)]
    pub(super) row_reads: Rc<Cell<u64>>,
    /// The K root page, 0 for none.
    pub(super) root: u64,
}
impl<T: Clone> Clone for Tree<T> {
    fn clone(&self) -> Self {
        status(core_k::core_scene_retain(&mut self.pool.0.borrow_mut().p, self.root).unwrap()).expect("K root");
        Self {
            pool: self.pool.clone(),
            values: self.values.clone(),
            #[cfg(debug_assertions)]
            row_reads: self.row_reads.clone(),
            root: self.root,
        }
    }
}
impl<T> Default for Tree<T> {
    fn default() -> Self {
        Self {
            pool: KPool::default(),
            values: Pool::default(),
            #[cfg(debug_assertions)]
            row_reads: Rc::default(),
            root: 0,
        }
    }
}
impl<T> Drop for Tree<T> {
    fn drop(&mut self) {
        self.pool.release(core::mem::take(&mut self.root));
    }
}
impl<T: Clone> Tree<T> {
    pub(super) fn empty_like(&self) -> Self {
        Self {
            pool: self.pool.clone(),
            values: self.values.clone(),
            #[cfg(debug_assertions)]
            row_reads: self.row_reads.clone(),
            root: 0,
        }
    }
    pub(super) fn read_row(&self, value: &Handle<T>) -> T {
        #[cfg(debug_assertions)]
        self.row_reads.set(self.row_reads.get().saturating_add(1));
        value.read(Clone::clone)
    }
    pub(super) fn len(&self) -> u32 {
        core_k::core_scene_len(&self.pool.0.borrow().p, self.root).unwrap()
    }
    pub(super) async fn drop_async(self) {
        self.drop_with_async(async |_| {}).await;
    }
    /// K gives back the pages only this directory holds and the references they hold;
    /// each row whose last reference went is offered to `drop_val` where this was its
    /// only handle, with a checkpoint for every sixteen pages given back.
    pub(super) async fn drop_with_async<F>(mut self, mut drop_val: F)
    where
        F: AsyncFnMut(T),
    {
        let root = core::mem::take(&mut self.root);
        if root == 0 {
            return;
        }
        let before = self.pool.page_stat(3);
        {
            let mut f = self.pool.0.borrow_mut();
            let f = &mut *f;
            status(core_k::core_scene_release(&mut f.p, &mut f.v, root).unwrap()).expect("K root");
        }
        let pages = self.pool.page_stat(3) - before;
        while let Some(row) = self.pool.reap_one() {
            if let Some(val) = row.take_sole() {
                drop_val(val).await;
            }
        }
        for _ in 0..pages / 16 {
            crate::stepped::yield_checkpoint().await;
        }
    }
    pub(super) fn get(&self, slot: u32) -> Option<T> {
        self.at(slot, |r| self.read_row(r))
    }
    pub(super) fn at<R>(&self, slot: u32, read: impl FnOnce(&Handle<T>) -> R) -> Option<R> {
        if slot >= SLOT_LIMIT {
            return None;
        }
        // The row is read where it is: a lookup retains nothing.
        let f = self.pool.0.borrow();
        let token = core_k::core_scene_get(&f.p, self.root, slot).unwrap();
        if token == 0 {
            return None;
        }
        Some(read(f.rows[(token - 1) as usize].as_ref().expect("K names a held row")))
    }
    pub(super) fn rank(&self, slot: u32) -> u32 {
        core_k::core_scene_rank(&self.pool.0.borrow().p, self.root, slot).unwrap()
    }
    pub(super) fn set(
        &mut self,
        slot: u32,
        value: Option<T>,
        #[cfg(debug_assertions)] counts: &mut CoreCounters,
    ) -> Result<(), CoreFault> {
        if slot >= SLOT_LIMIT {
            return Err(CoreFault::OutOfBounds);
        }
        let row = value.map(|v| self.values.put(v)).transpose()?;
        self.set_handle(
            slot,
            row,
            #[cfg(debug_assertions)]
            counts,
        )
    }
    /// Set `slot` through K (Tree::write in K): K copies each page another directory
    /// shares before changing it and refuses where the table runs out; the table grows
    /// first by the pages K says the write asks for.
    pub(super) fn set_handle(
        &mut self,
        slot: u32,
        value: Option<Handle<T>>,
        #[cfg(debug_assertions)] counts: &mut CoreCounters,
    ) -> Result<(), CoreFault> {
        let need = core_k::core_scene_need(&self.pool.0.borrow().p, self.root, slot, value.is_some()).unwrap();
        self.pool.room(need)?;
        let token = match value {
            Some(row) => self.pool.token(row)?,
            None => 0,
        };
        let mut res = [self.root, 0, 0];
        let code = {
            let mut f = self.pool.0.borrow_mut();
            let f = &mut *f;
            core_k::core_scene_set(&mut f.p, &mut f.v, &mut res, slot, token).unwrap()
        };
        self.root = res[0];
        #[cfg(debug_assertions)]
        {
            counts.directory_visits += res[1];
            counts.pages_prepared += res[2];
        }
        self.pool.reap();
        status(code)
    }
    pub(super) fn select(&self, index: u32) -> Option<T> {
        let f = self.pool.0.borrow();
        let token = core_k::core_scene_select(&f.p, self.root, index).unwrap();
        if token == 0 {
            return None;
        }
        Some(self.read_row(f.rows[(token - 1) as usize].as_ref().expect("K names a held row")))
    }
    /// Each row's handle in slot order.
    pub(super) fn each(&self, mut visit: impl FnMut(&Handle<T>)) {
        for i in 0..self.len() {
            let f = self.pool.0.borrow();
            let token = core_k::core_scene_select(&f.p, self.root, i).unwrap();
            visit(f.rows[(token - 1) as usize].as_ref().expect("K names a held row"));
        }
    }
}
