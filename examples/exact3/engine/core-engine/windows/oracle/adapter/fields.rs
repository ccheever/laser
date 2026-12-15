// Mechanical projection of typed rows into the portable slice ABI.
#[derive(Default)]
struct Fields<'a> {
    strings: Vec<(usize, &'a [u8])>,
    wide: bool,
    rows: Vec<u64>,
    text: Vec<u8>,
}

impl<'a> Fields<'a> {
    fn string(&mut self, s: &'a str) {
        self.strings.push((self.rows.len(), s.as_bytes()));
        let offset = self.text.len();
        if !self.wide && s.len() <= u32::MAX as usize - offset {
            self.text.extend_from_slice(s.as_bytes());
            self.rows.push((s.len() as u64) << 32 | offset as u64);
        } else {
            self.text = Vec::new();
            self.wide = true;
            self.rows.push(s.len() as u64);
        }
    }

    fn plan(p: &'a Plan) -> Self {
        let mut f = Self::default();
        f.rows.extend([
            p.routes.len() as u64,
            p.route_splits.len() as u64,
            p.route_windows.len() as u64,
            p.route_guards.len() as u64,
        ]);
        for r in &p.routes {
            f.string(p.str(r.name));
            f.string(p.str(r.pattern));
            f.rows.extend([
                r.tab as u64,
                r.notfound as u64,
                r.presentation as u64,
                r.parent.map_or(u32::MAX, |p| p.0) as u64,
            ]);
        }
        for s in &p.route_splits {
            f.rows
                .extend([s.route.0, s.width, s.min_width, s.min_pane, s.max_pane].map(u64::from));
        }
        for w in &p.route_windows {
            f.rows.extend([w.route.0 as u64, w.policy as u64]);
        }
        for g in &p.route_guards {
            f.rows.extend([g.route.0 as u64, g.redirect_to.0 as u64]);
            f.string(p.str(g.resources));
            f.string(p.str(g.pending_component));
            f.rows.push(g.hold_slot.map_or(u32::MAX, |s| s.0) as u64);
        }
        f
    }

    fn snapshot(nav: &'a NavSnapshot) -> Self {
        let mut f = Self::default();
        f.rows.extend([
            nav.schema_version as u64,
            nav.plan_route_digest,
            nav.auth_epoch,
        ]);
        f.string(&nav.router.tab);
        f.rows
            .extend([nav.router.next, nav.router.tabs.len() as u64]);
        for tab in &nav.router.tabs {
            f.string(&tab.name);
            f.rows.push(tab.stack.len() as u64);
            for entry in &tab.stack {
                f.rows.push(entry.id);
                for s in [&entry.name, &entry.url, &entry.tab, &entry.fragment] {
                    f.string(s);
                }
                f.rows.push(entry.params.len() as u64);
                for (key, value) in entry.params.iter() {
                    f.string(key);
                    f.string(value);
                }
            }
        }
        f
    }
}
