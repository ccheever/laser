// The caller lends four words per dependency. Keep the concrete keys,
// PreparedMap, typed staging and game callbacks in their native projection.
fn views_save_reads(d: &Dependencies, words: &mut Vec<u64>) {
    words.extend([d.first, d.own.len() as u64, d.other.len() as u64, 0]);
    for &mask in &d.own {
        words.extend([mask, 0, 0, 0]);
    }
    for &dep in &d.other {
        let (tag, a, b) = match dep {
            Dep::Row(c, i) => (1, c as u64, u64::from(i)),
            Dep::Column(c) => (2, c as u64, 0),
            Dep::Resource(c) => (3, c as u64, 0),
            #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
            Dep::Look(a, b) => (4, a, b),
            Dep::Life(i) => (5, u64::from(i), 0),
            Dep::Lives => (6, 0, 0),
            Dep::Epoch(i) => (7, u64::from(i), 0),
            Dep::Tick => (8, 0, 0),
            Dep::Revision => (9, 0, 0),
            Dep::Reset => (10, 0, 0),
            Dep::Before((a, b)) => (11, u64::from(a), u64::from(b)),
        };
        words.extend([tag, a, b, 0]);
    }
}

fn views_load_reads(rows: &mut std::slice::ChunksExact<'_, u64>) -> Dependencies {
    let head = rows.next().unwrap();
    let mut d = Dependencies {
        first: head[0],
        ..Dependencies::default()
    };
    for _ in 0..head[1] {
        d.own.push(rows.next().unwrap()[0]);
    }
    for _ in 0..head[2] {
        let word = rows.next().unwrap();
        let (a, b) = (word[1], word[2]);
        d.other.push(match word[0] {
            1 => Dep::Row(a as usize, b as u32),
            2 => Dep::Column(a as usize),
            3 => Dep::Resource(a as usize),
            #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
            4 => Dep::Look(a, b),
            5 => Dep::Life(a as u32),
            6 => Dep::Lives,
            7 => Dep::Epoch(a as u32),
            8 => Dep::Tick,
            9 => Dep::Revision,
            10 => Dep::Reset,
            11 => Dep::Before((a as u32, b as u32)),
            _ => unreachable!(),
        });
    }
    d
}

fn views_group(g: &Group, words: &mut Vec<u64>) -> Group {
    let start = words.len();
    words.extend([g.component, u64::from(g.initialized), 0, 0]);
    let mut projected = Group {
        at: g.at,
        component: 0,
        initialized: false,
        scopes: Default::default(),
        world: None,
        users: g.users.clone(),
        columns: g.columns.clone(),
        kinds: g.kinds.clone(),
    };
    let mut save = |index: u32, s: &Scope| {
        words[start + 2] += 1;
        words.extend([u64::from(index), s.stage as u64, s.epoch, 0]);
        views_save_reads(&s.reads, words);
        Scope {
            rows: s.rows.clone(),
            ..Scope::default()
        }
    };
    for &page in &g.scopes.pages {
        for offset in 0..512 {
            let i = page * 512 + offset;
            if let Some(s) = g.scopes.get(i) {
                *projected.scopes.entry(i) = Some(save(i, s));
                projected.scopes.resize(i, true, false);
            }
        }
    }
    projected.world = g.world.as_ref().map(|s| save(u32::MAX, s));
    projected
}

impl Scopes {
    pub(crate) fn views_detach(&self) -> (Self, Vec<u64>) {
        let mut words = vec![
            self.epoch,
            self.since.0,
            self.reset.0,
            self.tick.0,
            self.stale as u64,
            self.unfinished as u64,
            self.sequence_published as u64,
            0,
        ];
        views_save_reads(&self.outside, &mut words);
        views_save_reads(&self.outside_staging, &mut words);
        let projection = Self {
            // PROJECTION
        };
        (projection, words)
    }

    pub(crate) fn views_restore(&mut self, words: &[u64], header: [u64; 2]) {
        self.settings = match header[0] {
            32 => None,
            _ => panic!("invalid proof settings"),
        };
        #[cfg(debug_assertions)]
        self.faults.set(header[1]);
        let mut rows = words.chunks_exact(4);
        let clocks = rows.next().unwrap();
        self.epoch = clocks[0];
        self.since = Revision(clocks[1]);
        self.reset = Revision(clocks[2]);
        self.tick = crate::Tick(clocks[3]);
        let flags = rows.next().unwrap();
        self.stale = flags[0] != 0;
        self.unfinished = flags[1] != 0;
        self.sequence_published = flags[2] != 0;
        self.outside = views_load_reads(&mut rows);
        self.outside_staging = views_load_reads(&mut rows);
        for g in &mut self.groups {
            let meta = rows.next().unwrap();
            g.component = meta[0];
            g.initialized = meta[1] != 0;
            for _ in 0..meta[2] {
                let info = rows.next().unwrap();
                let scope = g.scope_mut(info[0] as u32);
                scope.stage = info[1] as usize;
                scope.epoch = info[2];
                scope.reads = views_load_reads(&mut rows);
            }
        }
        assert!(rows.next().is_none());
    }
}
