/// The multi-view index. K's GsViewSlots owns the ids by slot, the table from
/// id to slot, the dirty list, each slot's place in it, the settled epoch and
/// the development counters (`slots.lsrk`). Rust keeps the owner handle.
struct ViewIndex(std::cell::RefCell<slots_k::host::Session>);

impl ViewIndex {
    fn two(first: ViewId, second: ViewId) -> Self {
        let mut k = slots_k::host::Session::new(1).expect("view index storage");
        k.create(0).expect("view index storage");
        let index = Self(std::cell::RefCell::new(k));
        index.insert(first, 0);
        index.insert(second, 1);
        index
    }

    fn insert(&self, id: ViewId, at: usize) {
        let at = u32::try_from(at).expect("view slot");
        assert!(
            self.0.borrow_mut().insert(0, id.0, at).expect("view index"),
            "view index refused an insertion"
        );
    }

    fn found(&self, id: ViewId) -> (Option<usize>, usize) {
        let found = self.0.borrow_mut().find(0, id.0).expect("view index");
        let slot = (found & 0xffff_ffff) as usize;
        ((slot != 0).then(|| slot - 1), (found >> 32) as usize)
    }
}

impl ViewSlots for ViewIndex {
    fn get(&self, key: &ViewKey) -> Option<usize> {
        let (slot, _compared) = self.found(key.id);
        #[cfg(debug_assertions)]
        if let Some(count) = key.comparisons.as_ref() {
            count.set(count.get() + _compared);
        }
        slot
    }

    fn insert(&mut self, id: ViewId, at: usize) {
        ViewIndex::insert(self, id, at);
    }

    fn remove(&mut self, id: ViewId, at: usize, views: &[View]) {
        let mut k = self.0.borrow_mut();
        debug_assert_eq!(k.count(0).expect("view index") as usize, views.len() + 1);
        let at = u32::try_from(at).expect("view slot");
        assert!(k.remove(0, id.0, at).expect("view index"), "view index refused a removal");
    }

    fn settled_at(&self, epoch: u64) -> bool {
        self.0.borrow_mut().dirty_count(0, epoch).expect("view index") != u32::MAX
    }

    fn any_dirty(&self, epoch: u64, wants: &mut dyn FnMut(usize) -> bool) -> Option<bool> {
        let n = self.0.borrow_mut().dirty_count(0, epoch).expect("view index");
        if n == u32::MAX {
            return None;
        }
        for i in 0..n {
            let at = self.0.borrow_mut().dirty_slot(0, i).expect("view index");
            if wants(at as usize) {
                return Some(true);
            }
        }
        Some(false)
    }

    fn dirty(&mut self, at: usize) {
        let at = u32::try_from(at).expect("view slot");
        assert!(self.0.get_mut().mark(0, at).expect("view index"), "view index refused a slot");
    }

    fn invalidate(&mut self) {
        self.settle(None);
    }

    fn settle(&mut self, epoch: Option<u64>) {
        let k = self.0.get_mut();
        assert!(k.settle(0, u32::from(epoch.is_some()), epoch.unwrap_or(0)).expect("view index"));
    }

    #[cfg(debug_assertions)]
    fn rewrites(&self) -> usize {
        self.0.borrow_mut().rewrites(0).expect("view index") as usize
    }

    #[cfg(debug_assertions)]
    fn shifts(&self) -> bool {
        self.0.borrow_mut().shifts(0).expect("view index")
    }

    #[cfg(debug_assertions)]
    fn seed_shifts(&mut self) {
        assert!(self.0.get_mut().seed_shifts(0).expect("view index"));
    }

    #[cfg(debug_assertions)]
    fn dirty_visits(&self) -> usize {
        self.0.borrow_mut().dirty_visits(0).expect("view index") as usize
    }

    #[cfg(debug_assertions)]
    fn seed_dirty_scan(&mut self) {
        assert!(self.0.get_mut().seed_scan(0).expect("view index"));
    }
}

