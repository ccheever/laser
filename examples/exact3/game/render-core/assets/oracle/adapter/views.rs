use exact_game_core::ViewId;

struct WorldUsers {
    state: k::RcAssetsUsers,
    ids: Vec<u32>,
}
impl Default for WorldUsers {
    fn default() -> Self {
        Self {
            state: k::RcAssetsUsers { many: 0, count: 0, one: 0 },
            ids: Vec::new(),
        }
    }
}

impl WorldUsers {
    fn change(&mut self, view: ViewKey, add: bool, keep: bool, _counters: &mut RenderCounters) {
        let mut event = k::rc_assets_user(&mut self.state, &mut self.ids, view.0.0, add, keep).unwrap();
        if event == 16 {
            self.ids.resize(self.state.count as usize + 1, 0);
            event = k::rc_assets_user(&mut self.state, &mut self.ids, view.0.0, add, keep).unwrap();
        }
        assert!(event < 16);
        if event & 8 != 0 {
            self.ids = Vec::new();
        }
        #[cfg(debug_assertions)]
        {
            _counters.geometry_user_set_ops += (event & 3) as u64;
            _counters.geometry_user_sets[0] += (event >> 2 & 1) as u64;
            _counters.geometry_user_sets[1] += (event >> 3 & 1) as u64;
        }
    }

    fn wake(&self, tracking: bool, shared: &mut KeySet<ScopeKey>) {
        for cursor in 0..=u32::MAX {
            match k::rc_assets_wake(tracking, &self.state, &self.ids, cursor).unwrap() {
                4294967297 => break,
                4294967296 => shared.insert(ScopeKey(None)),
                id => shared.insert(ScopeKey(Some(ViewId(id.try_into().unwrap())))),
            };
        }
    }
}

#[derive(Default)]
struct WorldViews {
    drawn: Index<Vec<u64>>,
    users: Vec<Vec<WorldUsers>>,
    scratch: Vec<u64>,
    tracking: bool,
}

impl WorldViews {
    fn users(&mut self, key: u64) -> &mut WorldUsers {
        let (producer, geometry) = ((key >> 32) as usize, key as u32 as usize);
        if self.users.len() <= producer {
            self.users.resize_with(producer + 1, Vec::new);
        }
        let row = &mut self.users[producer];
        if row.len() <= geometry {
            row.resize_with(geometry + 1, WorldUsers::default);
        }
        &mut row[geometry]
    }

    fn draw(rows: &mut Vec<u64>, producer: u32, geometry: u32, emits: bool, overlay: bool) {
        let used = rows.len().try_into().unwrap();
        rows.push(0);
        let n = k::rc_assets_draw(rows, used, producer, geometry, emits, overlay).unwrap();
        assert_ne!(n, u32::MAX);
        rows.truncate(n as usize);
    }

    fn visit(&mut self, view: ViewKey, old: &[u64], now: &[u64], rebuild: bool, keep: bool, counters: &mut RenderCounters) {
        let (mut a, mut b) = (0, 0);
        loop {
            let event = k::rc_assets_delta(old, now, a, b, self.tracking, rebuild).unwrap();
            if event == 0 { break; }
            #[cfg(debug_assertions)]
            { counters.geometry_user_visits += 1; }
            if event & 4 != 0 {
                self.users(old[a as usize]).change(view, false, keep, counters);
            }
            if event & 8 != 0 {
                self.users(now[b as usize]).change(view, true, keep, counters);
            }
            a += event & 1;
            b += (event >> 1) & 1;
        }
    }
}

impl GeometryViews for WorldViews {
    fn update(&mut self, view: ViewKey, planned: &[Vec<crate::frame::Plan>], [rebuild,keep]: [bool;2], counters: &mut RenderCounters) {
        let mut now = std::mem::take(&mut self.scratch);
        now.clear();
        for plan in planned.iter().flatten() {
            for batch in &plan.batches {
                Self::draw(&mut now, plan.producer as u32, batch.geometry, batch.emits(), batch.scope.is_some());
            }
        }
        let old = self.drawn.get_mut(view.0.0).map(std::mem::take).unwrap_or_default();
        self.visit(view, &old, &now, rebuild, keep, counters);
        self.drawn.set(view.0.0, now);
        self.scratch = old;
    }

    fn forget(&mut self, view: ViewKey, keep: bool, counters: &mut RenderCounters) {
        if let Some(row) = self.drawn.get_mut(view.0.0) {
            let old = std::mem::take(row);
            self.drawn.erase(view.0.0);
            self.visit(view, &old, &[], false, keep, counters);
        }
    }

    fn wake(&self, producer: u32, geometry: u32, shared: &mut KeySet<ScopeKey>) {
        self.users.get(producer as usize)
            .and_then(|row| row.get(geometry as usize))
            .unwrap_or(&WorldUsers::default()).wake(self.tracking, shared);
    }

    fn tracking(&self) -> bool { self.tracking }

    fn drawn(&self, view: ViewKey) -> Option<&[u64]> {
        let slot = self.drawn.locate(view.0.0)?;
        self.drawn.values[slot].as_deref()
    }
}
