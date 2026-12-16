impl ColdObsSink {
    fn update(&mut self, command: u32, serial: u64) -> (u32, u32) {
        #[cfg(debug_assertions)]
        let leaves = self.drained_leaf_questions;
        #[cfg(not(debug_assertions))]
        let leaves = 0u32;
        let mut row = [
            self.pass_serial, self.last_serial, self.drained_questions.into(), leaves.into(), 0, 0,
        ];
        let op = jobs_k::ffi::la_jobs_sink(&mut row, command, serial, cfg!(debug_assertions)).unwrap();
        self.pass_serial = row[0];
        self.last_serial = row[1];
        self.drained_questions = row[2] as u32;
        #[cfg(debug_assertions)]
        { self.drained_leaf_questions = row[3] as u32; }
        match op {
            1 => {
                self.records.clear();
                self.bookmarks.clear();
            }
            2 => (),
            _ => panic!("invalid sink action"),
        }
        (row[4] as u32, row[5] as u32)
    }

    fn stage(&mut self, obs: ColdObs) {
        let sizes = obs.intrinsic_sizes.unwrap_or_default();
        let words = [
            obs.parent.index.into(), obs.parent.generation.into(), obs.parent_solver as u64,
            obs.parent_run, obs.child.index.into(), obs.child.generation.into(), obs.child_solver as u64,
            obs.child_run.is_some().into(), obs.child_run.unwrap_or(0), obs.fragment.0.into(),
            obs.space.0.into(), obs.ineligible.into(), obs.measure_unconstrained_block.into(),
            obs.intrinsic_sizes.is_some().into(), sizes.min_content.raw() as u32 as u64,
            sizes.max_content.raw() as u32 as u64,
        ];
        let mut row = [0; 8];
        assert!(jobs_k::ffi::la_jobs_stage(&words, &mut row).unwrap());
        self.records.push(row);
    }

    fn mark(&mut self, node: NodeKey, fragment: FragmentId, serial: u64) {
        let mut row = [0; 3];
        match jobs_k::ffi::la_jobs_stage_mark(node.index, node.generation, fragment.0, serial, &mut row).unwrap() {
            0 => (),
            1 => self.bookmarks.push(row),
            _ => panic!("missing bookmark storage"),
        }
    }
}

fn cold_node(word: u64) -> NodeKey {
    NodeKey { index: word as u32, generation: (word >> 32) as u32 }
}

fn cold_observation(row: [u64; 8]) -> ColdObs {
    let solvers = [
        Solver::Block, Solver::Flex, Solver::Grid, Solver::Table,
        Solver::Sticky, Solver::Columns, Solver::Shapes, Solver::Balance,
    ];
    ColdObs {
        parent: cold_node(row[0]),
        parent_run: row[1],
        child: cold_node(row[2]),
        child_run: (row[6] & 1 != 0).then_some(row[3]),
        fragment: FragmentId(row[4] as u32),
        space: SpaceId((row[4] >> 32) as u32),
        parent_solver: solvers[row[5] as u32 as usize],
        child_solver: solvers[(row[5] >> 32) as usize],
        ineligible: row[6] & 2 != 0,
        measure_unconstrained_block: row[6] & 4 != 0,
        intrinsic_sizes: (row[6] & 8 != 0).then_some(MinMaxSizes {
            min_content: LayoutUnit::from_raw(row[7] as i32),
            max_content: LayoutUnit::from_raw((row[7] >> 32) as i32),
        }),
    }
}

impl ColdContext<'_> {
    fn transient(&mut self, mark: bool) -> bool {
        let flags = jobs_k::ffi::la_jobs_transient(self.transient_decline, mark).unwrap();
        self.transient_decline = flags & 2 != 0;
        flags & 1 != 0
    }

    fn scope(&mut self, saved: &mut [u64; 6], enter: bool, accepted: bool, child: Option<FragmentId>) {
        let previous = |id: Option<FragmentId>| id.map_or(0, |id| 1u64 << 32 | u64::from(id.0));
        let (records, marks) = self.obs_mark();
        let mut state = [
            self.scope_ids[0], self.scope_ids[1], previous(self.prev), records as u64, marks as u64, self.transient_decline.into(),
        ];
        assert!(jobs_k::ffi::la_jobs_scope(&mut state, saved, enter, accepted, self.obs.is_some(), previous(child)).unwrap());
        self.transient_decline = state[5] != 0;
        self.scope_ids.copy_from_slice(&state[..2]);
        self.prev = (state[2] != 0).then_some(FragmentId(state[2] as u32));
        if let Some(sink) = self.obs.as_deref_mut() {
            sink.records.truncate(state[3] as usize);
            sink.bookmarks.truncate(state[4] as usize);
        }
    }
}

// Only handles cross polls. K owns both row types, the valid prefix and
// the read cursor. Absolute positions can exceed one u32-length loan.
#[derive(Default)]
pub(crate) struct ColdRows<const N: usize> {
    pages: Vec<jobs_k::cold_page::host::Session>,
    len: usize,
}
impl<const N: usize> ColdRows<N> {
    fn len(&self) -> usize { self.len }
    fn clear(&mut self) { self.truncate(0); }

    fn push(&mut self, row: [u64; N]) {
        if self.len % 4096 == 0 {
            let mut page = jobs_k::cold_page::host::Session::new(1).unwrap();
            page.create(0).unwrap();
            self.pages.push(page);
        }
        let page = self.pages.last_mut().unwrap();
        let used = page.la_jobs_cold_append(0, &row).unwrap();
        assert_ne!(used, 0);
        self.len = (self.pages.len() - 1) * 4096 + used as usize;
    }

    fn truncate(&mut self, keep: usize) {
        if keep >= self.len { return; }
        self.pages.truncate(keep.div_ceil(4096));
        if keep % 4096 != 0 {
            let page = self.pages.last_mut().unwrap();
            assert_eq!(page.la_jobs_cold_cut(0, (keep % 4096) as u32).unwrap(), 1);
        }
        self.len = keep;
    }

    fn drain(&mut self, _: core::ops::RangeFull) -> impl Iterator<Item = [u64; N]> {
        let mut pages = core::mem::take(&mut self.pages);
        (0..core::mem::take(&mut self.len)).map(move |i| {
            let mut row = [0; N];
            assert_eq!(pages[i / 4096].la_jobs_cold_next(0, &mut row).unwrap(), 1);
            row
        })
    }
}
