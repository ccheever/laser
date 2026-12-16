use exact_game_core::ViewId;

// These initialized loans hold no host-side map or membership cursor.
#[derive(Default)]
struct WorldViews {
    state: k::RcAssetsWorld,
    seats: Vec<k::RcAssetsSeat>,
    draws: Vec<u64>,
    owners: Vec<k::RcAssetsOwner>,
    ids: Vec<u32>,
    scratch: Vec<u64>,
}

impl WorldViews {
    fn draw(rows: &mut Vec<u64>, producer: u32, geometry: u32, emits: bool, overlay: bool) {
        let used = rows.len().try_into().unwrap();
        rows.push(0);
        let n = k::rc_assets_draw(rows, used, producer, geometry, emits, overlay).unwrap();
        assert_ne!(n, u32::MAX);
        rows.truncate(n as usize);
    }

    fn publish(&mut self, view: ViewKey, now: &[u64], forget: bool, rebuild: bool,
               keep: bool, _counters: &mut RenderCounters) {
        fn lend<T: Default + Clone>(rows: &mut Vec<T>, live: u32, extra: usize) {
            let n = (live as usize + extra).min(u32::MAX as usize);
            if n > rows.len() { rows.resize(n, T::default()); }
        }
        lend(&mut self.seats, self.state.seats, usize::from(!forget));
        lend(&mut self.draws, self.state.used, now.len());
        if self.tracking() {
            lend(&mut self.owners, self.state.owners, now.len());
            lend(&mut self.ids, self.state.members, now.len());
        }
        assert!(k::rc_assets_world(&mut self.state, &mut self.seats, &mut self.draws,
            &mut self.owners, &mut self.ids, view.0.0, now, forget, rebuild, keep).unwrap());
        #[cfg(debug_assertions)]
        {
            _counters.geometry_user_visits += self.state.visits;
            _counters.geometry_user_set_ops += self.state.ops;
            _counters.geometry_user_sets[0] += self.state.made;
            _counters.geometry_user_sets[1] += self.state.freed;
        }
    }
}

impl GeometryViews for WorldViews {
    fn update(&mut self, view: ViewKey, planned: &[Vec<crate::frame::Plan>], [rebuild,keep]: [bool;2], counters: &mut RenderCounters) {
        let mut now = std::mem::take(&mut self.scratch);
        now.clear();
        for plan in planned.iter().flatten() {
            for batch in &plan.batches {
                Self::draw(&mut now, u32::try_from(plan.producer).unwrap(), batch.geometry, batch.emits(), batch.scope.is_some());
            }
        }
        self.publish(view, &now, false, rebuild, keep, counters);
        self.scratch = now;
    }

    fn forget(&mut self, view: ViewKey, keep: bool, counters: &mut RenderCounters) {
        self.publish(view, &[], true, false, keep, counters);
    }

    fn wake(&self, producer: u32, geometry: u32, shared: &mut KeySet<ScopeKey>) {
        for cursor in 0..=u32::MAX {
            match k::rc_assets_scope(&self.state, &self.owners, &self.ids, producer, geometry, cursor).unwrap() {
                4294967297 => break,
                4294967296 => shared.insert(ScopeKey(None)),
                id => shared.insert(ScopeKey(Some(ViewId(id.try_into().unwrap())))),
            };
        }
    }

    fn tracking(&self) -> bool { self.state.tracking != 0 }

    fn drawn(&self, view: ViewKey) -> Option<&[u64]> {
        let range = k::rc_assets_saved(&self.seats, self.state.seats, view.0.0).unwrap();
        if range == u64::MAX { return None; }
        let start = (range >> 32) as usize;
        Some(&self.draws[start..start + range as u32 as usize])
    }
}
