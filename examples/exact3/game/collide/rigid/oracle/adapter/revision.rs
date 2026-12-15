struct SourceView<'a> {
    pages: Pages<'a>,
    owner: Entity,
    version: u64,
    tally: u64,
    span: [u64; 2],
}
impl HeightReceipt {
    fn view(&self) -> SourceView<'_> {
        SourceView {
            pages: self.pages(),
            owner: self.owner,
            version: self.version,
            tally: self.tally,
            span: self.span_words(),
        }
    }
}
impl TileReceipt {
    fn view(&self) -> SourceView<'_> {
        SourceView {
            pages: self.pages(),
            owner: self.owner,
            version: self.revision,
            tally: self.through,
            span: self.span_words(),
        }
    }
}
fn distinct(a: &mut Vec<u64>) {
    check_rows(a.len(), 1);
    let n = k::rg_unique(a).unwrap();
    a.truncate(index(n))
}
struct Attempt<'a> {
    now: Pages<'a>,
    before: Option<SourceView<'a>>,
    owner: Entity,
    since: u64,
    tally: u64,
    writes: &'a [[i32; 2]],
    proof: bool,
}
impl Attempt<'_> {
    fn run(&self, budget: &mut Budget) -> Result<([u64; 14], Vec<Change>), SourceError> {
        let owner = self.owner;
        let old = self.before.as_ref();
        let span = old.map_or([0; 2], |v| v.span);
        let a = [
            budget.faults.bits(),
            entity(owner),
            old.is_some().into(),
            old.map_or(0, |v| entity(v.owner)),
            self.since,
            count(self.writes.len()),
            old.map_or(0, |v| v.version),
            old.map_or(0, |v| v.tally),
            self.tally,
            self.now.chunks(),
            budget.limit[0],
            budget.used[0],
            budget.limit[1],
            budget.used[1],
            self.proof.into(),
            span[0],
            span[1],
        ];
        let mut b = [0; 14];
        let mut changes = vec![];
        let code = self.drive(&a, &mut b, budget.faults, &mut changes);
        let code = k::rg_finish(&a, code, &mut b).unwrap();
        match code {
            6 => panic!("a receipt holds every sample of its grid"),
            8 => panic!("packed row count exceeds the K slice limit"),
            9 => panic!("attempt to subtract with overflow"),
            10 => panic!("attempt to add with overflow"),
            _ => {}
        }
        budget.used = [b[0], b[1]];
        match code {
            0 => Ok((b, changes)),
            2 => Err(SourceError::Grid { owner }),
            3 => Err(budget.capacity(owner, b[4], b[2], b[3])),
            4 => Err(SourceError::Unrepresentable {
                owner,
                part: Part::cell(cell(b[10])),
            }),
            5 => Err(SourceError::Provenance { owner }),
            _ => unreachable!(),
        }
    }
    fn drive(&self, a: &[u64], b: &mut [u64], f: Faults, changes: &mut Vec<Change>) -> u32 {
        let now = self.now;
        let grid = now.grid();
        let prior = self.before.as_ref().map(|v| v.pages);
        let start = k::rg_revise(a, &grid, &prior.map(Pages::grid).unwrap_or_default(), b).unwrap();
        if start != 0 {
            return start;
        }
        if b[5] == 0 {
            let addresses: Box<dyn Iterator<Item = u64>> = match now {
                Pages::Field(_, g) => Box::new(g.requests()),
                Pages::Tiles(layer) => Box::new(chunks(None, layer, 0).keys.into_iter()),
            };
            for p in addresses {
                let status = k::rg_accept(&grid, f.bits(), p, 0, now.read(p), b).unwrap();
                if status != 0 {
                    return status;
                }
            }
            return 0;
        }
        let before = prior.unwrap();
        let mut writes: Vec<_> = self.writes[index(b[6])..]
            .iter()
            .copied()
            .map(key)
            .collect();
        distinct(&mut writes);
        for &p in &writes {
            let status = k::rg_accept(&grid, f.bits(), p, before.read(p), now.read(p), b).unwrap();
            if status != 0 {
                return status;
            }
        }
        let status = k::rg_prove(a, b).unwrap();
        if status != 0 {
            return status;
        }
        let mut candidates = vec![];
        for p in writes {
            let mut tmp = [0; 64];
            let n = k::rg_dirty(p, f.bits(), now.field(), &mut tmp).unwrap();
            candidates.extend_from_slice(&tmp[..index(n)])
        }
        if b[12] != 0 {
            match (before, now) {
                (_, Pages::Field(_, g)) => candidates.extend(g.requests()),
                (Pages::Tiles(l), Pages::Tiles(r)) => candidates.extend(chunks(Some(l), r, 2).keys),
                _ => unreachable!(),
            }
        }
        distinct(&mut candidates);
        for p in candidates {
            let old = before.geometry(p, f, 0);
            let new = now.geometry(p, f, 0);
            if !now.field() && new.is_some() {
                let status = k::rg_represent(p, f.bits(), b).unwrap();
                if status != 0 {
                    return status;
                }
            }
            if k::rg_changed(row(&old), row(&new), f.bits(), now.field()).unwrap() {
                changes.push(Change {
                    part: Part::cell(cell(p)),
                    old,
                    new,
                });
            }
        }
        0
    }
}
impl RigidSource for RigidTiles<'_> {
    type Receipt = TileReceipt;
    fn binding(&self) -> Binding {
        self.binding
    }
    fn motion(&self) -> SourceMotion {
        self.motion
    }
    fn revise(
        &self,
        seen: &mut Option<TileReceipt>,
        budget: &mut Budget,
        each: &mut dyn FnMut(Change),
    ) -> Result<bool, SourceError> {
        let owner = self.binding.collider;
        self.motion.admitted(owner, budget.faults)?;
        let e = self.edits;
        let proof = self.watch.check(self.layer, e, budget.faults, true).0 == 5;
        let (b, changes) = Attempt {
            now: Pages::Tiles(self.layer),
            before: seen.as_ref().map(TileReceipt::view),
            owner,
            since: e.since,
            tally: e.through,
            writes: &e.cells,
            proof,
        }
        .run(budget)?;
        if b[11] == 0 {
            *seen = Some(TileReceipt {
                owner,
                revision: e.revision(),
                through: e.through,
                layer: Shared::new(self.layer.clone()),
                span: [cell(b[8]), cell(b[9])],
            });
        }
        changes.into_iter().for_each(each);
        Ok(b[5] != 0)
    }
}
impl RigidSource for RigidHeights<'_> {
    type Receipt = HeightReceipt;
    fn binding(&self) -> Binding {
        self.binding
    }
    fn motion(&self) -> SourceMotion {
        self.motion
    }
    fn revise(
        &self,
        seen: &mut Option<HeightReceipt>,
        budget: &mut Budget,
        each: &mut dyn FnMut(Change),
    ) -> Result<bool, SourceError> {
        let owner = self.binding.collider;
        self.motion.admitted(owner, budget.faults)?;
        let h = self.heights;
        let (b, changes) = Attempt {
            now: Pages::Field(&h.samples, h.grid),
            before: seen.as_ref().map(HeightReceipt::view),
            owner,
            since: h.since,
            tally: h.tally,
            writes: &h.written,
            proof: true,
        }
        .run(budget)?;
        if b[11] == 0 {
            *seen = Some(HeightReceipt {
                owner,
                version: h.version(),
                tally: h.tally,
                grid: h.grid,
                samples: h.samples.clone(),
                span: [real(b[8]), real(b[9])],
            });
        }
        changes.into_iter().for_each(each);
        Ok(b[5] != 0)
    }
}
