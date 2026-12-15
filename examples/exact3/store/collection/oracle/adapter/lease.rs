use col_boundary as k;
struct Lease {
    h: [u64; 15],
    demand: Demand,
    selection: (CollectionId, Vec<u8>),
    selection_prefix: Vec<Value>,
    view: View,
    presented: Option<View>,
    points: view_index::Index<change::Point>,
}
fn demand_words(d: &Demand) -> [u64; 5] {
    [
        d.collection as u64,
        d.before as u64,
        d.after as u64,
        match d.anchor {
            Anchor::Start => 0,
            Anchor::End => 1,
            Anchor::At(_) => 2,
        },
        d.velocity_rows_per_second.to_bits(),
    ]
}
fn same_identity(a: &Identity, b: &Identity) -> bool {
    k::col_reader_anchor(
        a.collection,
        b.collection,
        change::equal(&a.key, &b.key),
        true,
    )
    .unwrap()
}
fn same_location(a: &Located, b: &Located) -> bool {
    same_identity(&a.identity, &b.identity)
        && change::equal(&a.position.order, &b.position.order)
        && change::equal(&a.position.key, &b.position.key)
}
fn same_demand(a: &Demand, b: &Demand) -> bool {
    k::col_lease_equal(
        &demand_words(a),
        &demand_words(b),
        change::equal(&a.prefix, &b.prefix),
        match (&a.anchor, &b.anchor) {
            (Anchor::At(x), Anchor::At(y)) => same_location(x, y),
            _ => false,
        },
    )
    .unwrap()
}
impl<S: Store> Engine<'_, S> {
    pub(crate) fn read_at_head(&self, demand: &Demand, head: u64) -> Result<View, Refusal> {
        let reader = Reader::new(self, demand)?;
        self.fence(run::read(&reader, demand, None, false, head))
    }
    pub fn open(&mut self, demand: Demand) -> Result<Receipt, Refusal> {
        self.open_for(0, demand)
    }
    pub fn open_for(&mut self, grant: u64, demand: Demand) -> Result<Receipt, Refusal> {
        let mut h = [0; 15];
        match k::col_lease_open(&self.window.session, self.uncertain.get(), grant, &mut h).unwrap()
        {
            0 => (),
            1 => return Err(Refusal::LostAuthority),
            2 => return Err(Refusal::LeaseExists),
            3 => return Err(Refusal::Exhausted),
            _ => unreachable!(),
        }
        let (view, selection) = self.prepare_view(&demand, None, false, false)?;
        let mut active = Lease {
            h,
            selection_prefix: demand.prefix.clone(),
            selection,
            demand,
            view,
            presented: None,
            points: Default::default(),
        };
        active.remember();
        let receipt = active.issue(None)?;
        assert!(k::col_lease_publish(&mut self.window.session, &active.h).unwrap());
        self.window.lease = Some(Box::new(active));
        Ok(receipt)
    }
    pub fn move_to(&mut self, lease: u64, mut demand: Demand) -> Result<Option<Receipt>, Refusal> {
        let prior = self.lease(lease)?;
        let reader = Reader::new(self, &demand)?;
        let same = k::col_lease_prepare(
            &prior.h,
            prior.selection.0,
            demand.collection,
            &prior.selection.1,
            &reader.keys.prefix,
            false,
        )
        .unwrap()
            & 1
            != 0;
        if let Anchor::At(at) = &demand.anchor {
            if same {
                let key = crate::storage::primary_key(reader.collection, &at.identity.key)?;
                let point = prior.points.get(&key).and_then(|p| p.position.as_ref());
                let old = match &prior.demand.anchor {
                    Anchor::At(old) if same_identity(&old.identity, &at.identity) => {
                        Some(&old.position)
                    }
                    _ => None,
                };
                let held = prior
                    .view
                    .keys
                    .get(&key)
                    .and_then(|p| prior.view.rows.get(p))
                    .map(|r| &r.value.at.position);
                let pos =
                    match k::col_lease_anchor(same, point.is_some(), old.is_some(), held.is_some())
                        .unwrap()
                    {
                        1 => point,
                        2 => old,
                        3 => held,
                        _ => None,
                    };
                if let (Some(p), Anchor::At(at)) = (pos, &mut demand.anchor) {
                    at.position.clone_from(p)
                }
            }
        }
        let code = k::col_lease_move(&prior.h, same_demand(&prior.demand, &demand)).unwrap();
        match code {
            0 => Err(Refusal::Exhausted),
            1 => self.take_receipt(lease),
            2 => {
                let active = self.window.active_mut();
                let reuse = same && active.view.reuse(&demand).is_some();
                let forward =
                    k::col_run_forward(demand.velocity_rows_per_second.to_bits()).unwrap();
                for (edge, direction) in
                    [(&mut active.view.low, false), (&mut active.view.high, true)]
                {
                    let state = match edge.state {
                        EdgeState::Loaded => 0,
                        EdgeState::Filling => 1,
                        _ => 2,
                    };
                    match k::col_lease_edge(state, same, reuse, forward, direction).unwrap() {
                        0 => edge.state = EdgeState::Loaded,
                        1 => edge.state = EdgeState::Filling,
                        _ => (),
                    }
                }
                active.demand = demand;
                assert!(k::col_lease_advance(&mut active.h).unwrap());
                Ok(None)
            }
            _ => {
                let (view, selection) =
                    self.prepare_view(&demand, Some(prior), code == 3, false)?;
                let active = self.window.active_mut();
                active.demand = demand;
                assert!(k::col_lease_advance(&mut active.h).unwrap());
                active.settle(view, selection, true)?;
                active.issue(None).map(Some)
            }
        }
    }
    pub fn demand_generation(&self, id: u64) -> Result<u64, Refusal> {
        Ok(self.lease(id)?.h[2])
    }
    pub fn current(&self, id: u64) -> Result<&View, Refusal> {
        Ok(&self.lease(id)?.view)
    }
    pub fn close(&mut self, id: u64) -> Result<(), Refusal> {
        self.lease(id)?;
        self.window.end(None);
        Ok(())
    }
    pub fn take_receipt(&mut self, id: u64) -> Result<Option<Receipt>, Refusal> {
        let prior = self.lease(id)?;
        if !k::col_lease_pending(&prior.h).unwrap() {
            return Ok(None);
        }
        let (view, selection) = self.prepare_view(&prior.demand, Some(prior), false, true)?;
        let active = self.window.active_mut();
        let changed = active.settle(view, selection, false)?;
        active.answer(0, changed, 0)
    }
    pub fn return_credit(&mut self, id: u64, base: u64) -> Result<Option<Receipt>, Refusal> {
        let active = self.lease(id)?;
        let code = k::col_lease_credit(&active.h, base).unwrap();
        if code == 0 {
            return Ok(None);
        }
        let pending = (code & 16 != 0)
            .then(|| {
                self.prepare_view(&active.demand, Some(active), code & 32 != 0, code & 64 != 0)
            })
            .transpose()?;
        let active = self.window.active_mut();
        match k::col_lease_accept(&mut active.h, base).unwrap() {
            1 => active.presented = Some(active.view.clone()),
            2 => active.presented = None,
            3 => (),
            _ => unreachable!(),
        }
        if let Some((view, selection)) = pending {
            let changed = active.settle(view, selection, code & 8 != 0)?;
            return active.answer(code, changed, base);
        }
        Ok(None)
    }
    fn prepare_view(
        &self,
        demand: &Demand,
        lease: Option<&Lease>,
        reuse: bool,
        stationary: bool,
    ) -> Result<(View, (CollectionId, Vec<u8>)), Refusal> {
        let reader = Reader::new(self, demand)?;
        let selection = (demand.collection, reader.keys.prefix.clone());
        let plan = k::col_lease_prepare(
            lease.map_or(&[], |l| &l.h[..]),
            lease.map_or(0, |l| l.selection.0),
            selection.0,
            lease.map_or(&[], |l| &l.selection.1[..]),
            &selection.1,
            reuse,
        )
        .unwrap();
        let prior = lease.filter(|_| plan & 1 != 0);
        let mut head = prior.map_or(0, |l| l.h[11]);
        let mut reused = None;
        let mut done = 0;
        loop {
            done = k::col_refresh(plan, done, reused.is_some()).unwrap();
            match done {
                1 => reused = prior.unwrap().view.reuse(demand),
                2 => head = self.head(reader.source)?,
                3 => {
                    return self
                        .fence(run::read(&reader, demand, prior, stationary, head))
                        .map(|v| (v, selection))
                }
                4 => return Ok((reused.unwrap(), selection)),
                5 => {
                    let mut v = reused.unwrap();
                    v.head = head;
                    return Ok((v, selection));
                }
                _ => unreachable!(),
            }
        }
    }
    fn lease(&self, id: u64) -> Result<&Lease, Refusal> {
        if !k::col_lease_live(&self.window.session, id, self.uncertain.get()).unwrap() {
            return Err(Refusal::LostAuthority);
        }
        Ok(self.window.lease.as_deref().unwrap())
    }
}
impl Lease {
    fn remember(&mut self) {
        if let (Anchor::At(at), Some(anchor)) = (&mut self.demand.anchor, &self.view.anchor) {
            if k::col_lease_anchor(
                same_identity(&anchor.identity, &at.identity),
                true,
                false,
                false,
            )
            .unwrap()
                == 1
            {
                at.position.clone_from(&anchor.position)
            }
        }
    }
    fn settle(
        &mut self,
        view: View,
        selection: (CollectionId, Vec<u8>),
        explicit: bool,
    ) -> Result<bool, Refusal> {
        let same = self.presented.as_ref().is_some_and(|v| v.same(&view));
        let selected = k::col_lease_prepare(
            &self.h,
            self.selection.0,
            selection.0,
            &self.selection.1,
            &selection.1,
            false,
        )
        .unwrap()
            & 1
            != 0;
        let code = k::col_lease_settle(&mut self.h, explicit, same, selected).unwrap();
        if code == 0 {
            return Err(Refusal::Exhausted);
        }
        self.view = view;
        self.selection = selection;
        self.selection_prefix.clone_from(&self.demand.prefix);
        self.points.clear();
        self.remember();
        Ok(code == 2)
    }
    fn answer(
        &mut self,
        command: u32,
        changed: bool,
        base: u64,
    ) -> Result<Option<Receipt>, Refusal> {
        match k::col_lease_answer(command, changed).unwrap() {
            0 => Ok(None),
            1 => self.issue(None).map(Some),
            2 => self.issue(Some(base)).map(Some),
            _ => unreachable!(),
        }
    }
    fn issue(&mut self, repaired: Option<u64>) -> Result<Receipt, Refusal> {
        let changes = match k::col_lease_issue(
            &mut self.h,
            repaired.is_some(),
            repaired.unwrap_or_default(),
        )
        .unwrap()
        {
            0 => return Err(Refusal::Exhausted),
            1 => Changes::Reset(self.view.rows().cloned().collect()),
            2 => Changes::Edit(change::diff(self.presented.as_ref().unwrap(), &self.view)),
            _ => unreachable!(),
        };
        Ok(Receipt {
            grant: self.h[0],
            lease: self.h[1],
            generation: self.h[2],
            base: self.h[14],
            next: self.h[3],
            head: self.view.head,
            collection: self.demand.collection,
            prefix: self.demand.prefix.clone(),
            anchor: self.view.anchor.clone(),
            low: self.view.low.clone(),
            high: self.view.high.clone(),
            changes,
        })
    }
}
