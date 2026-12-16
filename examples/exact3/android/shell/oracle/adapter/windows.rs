pub(super) struct Windows<W> {
    state: [u64; 34],
    ids: [Option<WindowId>; 5],
    entries: [Option<Arc<Entry<W>>>; 5],
    facts: Option<RawViewFacts>,
    pub(super) density: Option<f32>,
}
impl<W> Default for Windows<W> {
    fn default() -> Self {
        Self {
            state: [0; 34],
            ids: Default::default(),
            entries: Default::default(),
            facts: None,
            density: None,
        }
    }
}
impl<W> Clone for Windows<W> {
    fn clone(&self) -> Self {
        Self {
            state: self.state,
            ids: self.ids.clone(),
            entries: self.entries.clone(),
            facts: self.facts,
            density: self.density,
        }
    }
}
pub(super) struct Handoff<W> {
    pending: Option<Arc<Entry<W>>>,
    releases: [ash::AshRelease; 4],
    pins: [Option<Arc<Entry<W>>>; 5],
    count: u32,
    pub(super) facts: Option<(WindowId, RawViewFacts)>,
}
impl<W: Send + 'static> Handoff<W> {
    pub(super) fn take(self, shared: &Arc<Shared<W>>) -> Option<Window<W>> {
        for step in 0.. {
            let request = ash::ash_handoff(self.count, step, self.pending.is_some()).unwrap();
            let index = (request >> 8) as usize;
            match request & 255 {
                0 => return None,
                1 => drop(
                    self.pins[self.releases[index].owner as usize]
                        .as_ref()
                        .unwrap()
                        .take(),
                ),
                2 => self.pins[self.releases[index].owner as usize]
                    .as_ref()
                    .unwrap()
                    .id
                    .end
                    .complete(),
                3 => shared.update(|state| {
                    for row in &self.releases[..self.count as usize] {
                        let entry = self.pins[row.receipt as usize].as_ref().unwrap();
                        state.windows.complete(&entry.id)
                    }
                }),
                4 => {
                    let entry = self.pending.as_ref().unwrap();
                    return Some(Window {
                        id: entry.id.clone(),
                        opened_at_ns: entry.opened_at_ns,
                        owner: Some(entry.take()),
                        shared: shared.clone(),
                    });
                }
                _ => unreachable!(),
            }
        }
        unreachable!()
    }
}
fn raw_words(facts: RawViewFacts) -> [u32; 19] {
    let mut words = [0; 19];
    words[..3].copy_from_slice(&[facts.width_px, facts.height_px, facts.density.to_bits()]);
    words[3..].copy_from_slice(
        [
            facts.status.0,
            facts.navigation.0,
            facts.caption.0,
            facts.cutout.0,
        ]
        .as_flattened(),
    );
    words
}
impl<W: Send + 'static> Windows<W> {
    fn snapshot(&self) -> [u64; 34] {
        let mut s = self.state;
        let active = ash::ash_refresh(&s).unwrap();
        for i in 1..5 {
            if active & (1 << i) != 0 {
                let id = self.ids[i].as_ref().unwrap();
                let requested = id.end.requested.load();
                assert!(ash::ash_observe_end(
                    &mut s,
                    i as u32,
                    requested.is_some(),
                    requested.as_deref().copied().unwrap_or(0),
                    id.completed()
                )
                .unwrap());
            }
        }
        s
    }
    pub(super) fn requested(&self, id: &WindowId) -> Option<Option<u64>> {
        let i = ash::ash_find(&self.state, id.sequence).unwrap() as usize;
        if i == 0 {
            return None;
        }
        match self.state[13 + i] {
            1 => Some(None),
            2 => Some(Some(self.state[17 + i])),
            _ => None,
        }
    }
    pub(super) fn end_all(&mut self, stamp: Option<u64>) {
        self.state = self.snapshot();
        ash::ash_end_all(&mut self.state, stamp.is_some(), stamp.unwrap_or(0)).unwrap();
        self.facts = None;
    }
    pub(super) fn complete(&mut self, id: &WindowId) {
        let slot = ash::ash_complete(&mut self.state, id.sequence).unwrap();
        self.ids[slot as usize] = None;
        if self.state[4] == 0 {
            self.facts = None
        }
    }
    pub(super) fn full(&mut self) -> bool {
        self.state = self.snapshot();
        let full = ash::ash_full(&mut self.state).unwrap();
        let retired = ash::ash_reclaim(&self.state).unwrap();
        for i in 1..5 {
            if retired & (1 << i) != 0 {
                self.ids[i] = None;
            }
        }
        if retired & 1 != 0 {
            self.facts = None
        }
        full
    }
    fn entry(
        &mut self,
        identity: &Arc<()>,
        offer: &Arc<Offer<W>>,
        at_ns: u64,
        staged: bool,
    ) -> Option<(WindowId, u32, bool)> {
        let result = ash::ash_entry(&mut self.state, staged).unwrap();
        if result == 0 {
            return None;
        }
        let slot = result & 7;
        let id = WindowId {
            crossing: identity.clone(),
            sequence: self.state[0],
            end: Arc::new(WindowEnd::default()),
        };
        self.ids[slot as usize] = Some(id.clone());
        self.entries[slot as usize] = Some(Arc::new(Entry {
            id: id.clone(),
            opened_at_ns: at_ns,
            offer: offer.clone(),
        }));
        Some((id, slot, result & 8 != 0))
    }
    fn publish(&mut self, slot: u32, staged: bool, facts: RawViewFacts, at_ns: u64) -> bool {
        self.state = self.snapshot();
        if !ash::ash_publish(&mut self.state, slot, staged, at_ns).unwrap() {
            return false;
        }
        self.facts = Some(facts);
        self.density = Some(facts.density);
        true
    }
    pub(super) fn open(
        &mut self,
        identity: &Arc<()>,
        offer: &Arc<Offer<W>>,
        at_ns: u64,
        facts: RawViewFacts,
    ) -> Option<WindowId> {
        let (id, slot, _) = self.entry(identity, offer, at_ns, false)?;
        self.publish(slot, false, facts, at_ns).then_some(id)
    }
    pub(super) fn stage(
        &mut self,
        identity: &Arc<()>,
        offer: &Arc<Offer<W>>,
        at_ns: u64,
    ) -> (Option<WindowId>, bool) {
        match self.entry(identity, offer, at_ns, true) {
            None => (None, false),
            Some((id, _, wake)) => (Some(id), wake),
        }
    }
    pub(super) fn publish_staged(
        &mut self,
        id: &WindowId,
        facts: RawViewFacts,
        at_ns: u64,
    ) -> bool {
        let local = self.ids[self.state[3] as usize]
            .as_ref()
            .is_some_and(|other| Arc::ptr_eq(&other.crossing, &id.crossing));
        let slot = ash::ash_staged_slot(&self.state, id.sequence, local).unwrap();
        self.publish(slot, true, facts, at_ns)
    }
    pub(super) fn update(&mut self, id: &WindowId, facts: RawViewFacts) -> (bool, bool) {
        self.state = self.snapshot();
        let result = ash::ash_update(
            &mut self.state,
            id.sequence,
            ash::ash_same_facts(
                self.facts.map(raw_words).as_slice().as_flattened(),
                &raw_words(facts),
            )
            .unwrap(),
        )
        .unwrap();
        if result == 2 {
            self.facts = Some(facts);
            self.density = Some(facts.density);
        }
        (result != 0, result == 2)
    }
    pub(super) fn invalidate(&mut self, id: &WindowId) -> bool {
        let clear = ash::ash_invalidate(&mut self.state, id.sequence).unwrap();
        if clear {
            self.facts = None
        }
        clear
    }
    pub(super) fn has_work(&self) -> bool {
        ash::ash_work(&self.snapshot()).unwrap() & 1 != 0
    }
    pub(super) fn needs_release(&self) -> bool {
        ash::ash_work(&self.snapshot()).unwrap() & 2 != 0
    }
    pub(super) fn can_drain(&self) -> bool {
        ash::ash_work(&self.snapshot()).unwrap() & 4 != 0
    }
    fn take(&mut self, all: bool) -> Handoff<W> {
        self.state = self.snapshot();
        let mut h = [0; 7];
        ash::ash_drain(&mut self.state, all, &mut h).unwrap();
        let mut releases = [ash::AshRelease::default(); 4];
        let count = ash::ash_releases(&h, &mut releases).unwrap();
        let mut pins = std::array::from_fn(|_| None);
        for row in &releases[..count as usize] {
            let i = row.owner as usize;
            pins[i] = self.entries[i].take();
        }
        if self.state[4] == 0 {
            self.facts = None
        }
        let facts = self.ids[h[1] as usize]
            .clone()
            .map(|id| (id, self.facts.unwrap()));
        Handoff {
            pending: self.entries[h[0] as usize].take(),
            releases,
            pins,
            count,
            facts,
        }
    }
    pub(super) fn take_ended(&mut self) -> Handoff<W> {
        self.take(false)
    }
    pub(super) fn drain(&mut self) -> Handoff<W> {
        self.take(true)
    }
    #[cfg(test)]
    pub(super) fn retired_count(&self) -> usize {
        self.state[5] as usize
    }
    #[cfg(test)]
    pub(super) fn is_empty(&self) -> bool {
        ash::ash_windows_empty(&self.state).unwrap()
    }
}
