use crate::rc_native as k;

// Stable backing loans, no host map. Only K interprets the directory
// and page words. Debug-only counters preserve the seeded fault hooks.
struct SparseSlots {
    tree: k::GDTree,
    nodes: Vec<u64>,
    data: Vec<u64>,
    len: usize,
    #[cfg(debug_assertions)]
    lookups: Cell<u64>,
    #[cfg(debug_assertions)]
    omit_writes: bool,
    #[cfg(debug_assertions)]
    omit_reads: bool,
}
impl Default for SparseSlots {
    fn default() -> Self {
        Self {
            tree: k::rc_index_new().unwrap(),
            nodes: Vec::new(),
            data: Vec::new(),
            len: 0,
            #[cfg(debug_assertions)]
            lookups: Cell::new(0),
            #[cfg(debug_assertions)]
            omit_writes: false,
            #[cfg(debug_assertions)]
            omit_reads: false,
        }
    }
}
impl SparseSlots {
    fn contains(&self, slot: u32) -> bool {
        #[cfg(debug_assertions)]
        if !self.omit_reads {
            self.lookups.set(self.lookups.get() + 1);
        }
        k::rc_sparse_has(&self.tree, &self.nodes, &self.data, slot).unwrap()
    }
    #[cfg(debug_assertions)]
    fn probe_run(&mut self, start: u32, len: u32) {
        for page in (start >> 12)..=((start + len - 1) >> 12) {
            self.lookups.set(self.lookups.get() + 1);
            std::hint::black_box(k::rc_sparse_has(&self.tree, &self.nodes, &self.data, page << 12).unwrap());
        }
    }
    fn commit(&mut self, tree: k::GDTree, counts: [u64; 4]) -> usize {
        assert_eq!(tree.code, 0);
        self.tree = tree;
        self.len = counts[0] as usize;
        #[cfg(debug_assertions)]
        self.lookups
            .set(self.lookups.get() + counts[2] + if self.omit_writes { 0 } else { counts[3] });
        counts[1] as usize
    }
    fn update_run(&mut self, start: u32, count: u32, add: bool) -> usize {
        let mut counts = [self.len as u64, 0, 0, 0];
        let mut next = k::rc_sparse_apply(
            &self.tree,
            &mut self.nodes,
            &mut self.data,
            &mut counts,
            start,
            count,
            add,
        )
        .unwrap();
        if next.code == 12 {
            let need = k::rc_sparse_need(&self.tree, start, count, add).unwrap();
            assert_ne!(need, u64::MAX);
            self.nodes.resize((need >> 32) as usize, 0);
            self.data.resize(need as u32 as usize, 0);
            next = k::rc_sparse_apply(
                &self.tree,
                &mut self.nodes,
                &mut self.data,
                &mut counts,
                start,
                count,
                add,
            )
            .unwrap();
        }
        self.commit(next, counts)
    }
    fn pop(&mut self, single: bool) -> Option<(u32, u32)> {
        let run = k::rc_sparse_first(&self.tree, &self.nodes, &self.data, single).unwrap();
        if run == 0 {
            return None;
        }
        #[cfg(debug_assertions)]
        self.lookups.set(self.lookups.get() + 1);
        let start = (run >> 32) as u32;
        let len = run as u32;
        self.update_run(start, len, false);
        Some((start, len))
    }
    fn drop_entities(&mut self) {
        let mut counts = [self.len as u64, 0, 0, 0];
        let next =
            k::rc_sparse_forget(&self.tree, &mut self.nodes, &self.data, &mut counts).unwrap();
        self.commit(next, counts);
    }
}
