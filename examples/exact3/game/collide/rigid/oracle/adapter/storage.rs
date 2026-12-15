impl Grid {
    fn words(self) -> [u64; 6] {
        let [x, y, z] = self.origin.map(u64::from);
        [x, y, z, self.spacing.into(), key(self.min), key(self.max)]
    }
    fn requests(self) -> impl Iterator<Item = u64> {
        let g = self.words();
        (0..).map_while(move |i| {
            let mut p = [0];
            k::rg_sample(&g, i, &mut p).unwrap().then_some(p[0])
        })
    }
}
fn settle(since: &mut u64, writes: &mut Vec<[i32; 2]>, through: u64) {
    let done = k::rg_settle(*since, count(writes.len()), through).unwrap();
    writes.drain(..index(done));
    *since = version(*since, done);
}
impl Heights {
    pub fn read(
        origin: Vec3,
        spacing: f32,
        min: [i32; 2],
        max: [i32; 2],
        mut height: impl FnMut([i32; 2]) -> f32,
    ) -> Self {
        let grid = Grid {
            origin: pack(origin).map(|v| v as u32),
            spacing: spacing.to_bits(),
            min,
            max,
        };
        let mut s = Self {
            grid,
            samples: PagedMap::new(),
            since: 0,
            written: vec![],
            tally: 0,
        };
        for p in grid.requests() {
            s.write(cell(p), height(cell(p)), Faults::NONE, true);
        }
        s
    }
    pub fn origin(&self) -> Vec3 {
        vec3(&self.grid.words())
    }
    pub fn spacing(&self) -> f32 {
        f32::from_bits(self.grid.spacing)
    }
    pub fn min(&self) -> [i32; 2] {
        self.grid.min
    }
    pub fn max(&self) -> [i32; 2] {
        self.grid.max
    }
    pub fn height(&self, s: [i32; 2]) -> Option<f32> {
        self.samples.get(&s).copied()
    }
    pub fn set(&mut self, s: [i32; 2], v: f32) -> bool {
        self.set_with(s, v, Faults::NONE)
    }
    pub fn set_with(&mut self, s: [i32; 2], v: f32, f: Faults) -> bool {
        self.write(s, v, f, false)
    }
    fn write(&mut self, s: [i32; 2], v: f32, f: Faults, init: bool) -> bool {
        let old = if init {
            u64::MAX
        } else {
            self.height(s).map_or(u64::MAX, raw)
        };
        let mut b = [0; 2];
        let action = k::rg_height(key(s), old, raw(v), self.tally, f.bits(), init, &mut b).unwrap();
        if action >= 2 {
            self.samples.insert(s, real(b[0]));
            self.tally = b[1]
        }
        if action == 3 {
            self.written.push(s)
        }
        action != 0
    }
    pub fn version(&self) -> u64 {
        version(self.since, count(self.pending()))
    }
    pub fn pending(&self) -> usize {
        self.written.len()
    }
    pub fn settle(&mut self, r: &HeightReceipt) {
        settle(&mut self.since, &mut self.written, r.version)
    }
}
struct Chunks {
    count: u64,
    delta: u64,
    keys: Vec<u64>,
}
fn chunks(last: Option<&Layer>, now: &Layer, request: u32) -> Chunks {
    let mut result = Chunks {
        count: 0,
        delta: 0,
        keys: vec![],
    };
    let mut visit = |c: [i32; 2]| {
        let flags = |l: &Layer| {
            l.chunk_map()
                .get(&c)
                .unwrap_or(&[Cell::EMPTY; 64])
                .map(|v| u64::from(v.flags))
        };
        let mut b = [0; 66];
        b[0] = result.delta;
        b[65] = result.count;
        let n = k::rg_chunk(
            key(c),
            &last.map(flags).unwrap_or([0; 64]),
            &flags(now),
            &mut b,
        )
        .unwrap();
        if n == 65 {
            panic!("attempt to add with overflow")
        }
        result.count = b[65];
        result.delta = b[0];
        result.keys.extend_from_slice(&b[1..=index(n)]);
    };
    match request {
        0 | 2 => now.chunk_map().iter().for_each(|(c, _)| visit(*c)),
        1 => now.changes(last.unwrap(), &mut visit),
        _ => (),
    }
    result
}
impl TileEdits {
    pub fn of(layer: &Layer) -> Self {
        Self {
            through: chunks(None, layer, 0).delta,
            ..Self::default()
        }
    }
    pub fn revision(&self) -> u64 {
        version(self.since, count(self.pending()))
    }
    pub fn pending(&self) -> usize {
        self.cells.len()
    }
    pub fn settle(&mut self, r: &TileReceipt) {
        settle(&mut self.since, &mut self.cells, r.revision)
    }
}
impl TileWatch {
    pub fn observe(
        &mut self,
        owner: Entity,
        l: &Layer,
        e: &mut TileEdits,
    ) -> Result<(), SourceError> {
        self.observe_with(owner, l, e, Faults::NONE)
    }
    fn check(&self, l: &Layer, e: &TileEdits, f: Faults, proof: bool) -> (u32, [u64; 3], Vec<u64>) {
        let mut a = [
            self.last.is_some() as u64,
            self.at,
            self.through,
            e.revision(),
            e.through,
            0,
            0,
            self.compared,
            0,
            self.tallied,
        ];
        let mut b = [0; 3];
        let request = k::rg_observe(proof.into(), f.bits(), &a, &mut b).unwrap();
        let changes = chunks(self.last.as_ref(), l, request);
        a[5] = count(changes.keys.len());
        a[6] = changes.delta;
        a[8] = changes.count;
        let status = k::rg_observe(if proof { 2 } else { 3 }, f.bits(), &a, &mut b).unwrap();
        (status, b, changes.keys)
    }
    pub fn observe_with(
        &mut self,
        owner: Entity,
        l: &Layer,
        e: &mut TileEdits,
        f: Faults,
    ) -> Result<(), SourceError> {
        let (action, b, keys) = self.check(l, e, f, false);
        if action == 7 {
            panic!("attempt to add with overflow")
        }
        self.compared = b[0];
        self.tallied = b[1];
        if action == 4 {
            return Err(SourceError::Provenance { owner });
        }
        if action == 6 {
            e.cells.extend(keys.into_iter().map(cell));
            e.through = b[2]
        }
        self.last = Some(l.clone());
        self.at = e.revision();
        self.through = e.through;
        Ok(())
    }
    pub fn compared(&self) -> u64 {
        self.compared
    }
    pub fn tallied(&self) -> u64 {
        self.tallied
    }
}
