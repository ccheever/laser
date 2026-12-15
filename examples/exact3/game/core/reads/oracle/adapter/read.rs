#[allow(unsafe_code, unused_imports, dead_code)]
mod k {
    #[link(name = "reads", kind = "static")]
    extern "C" {}
    include!(env!("READ_ABI"));
}

impl PartialEq for WorldInstance {
    fn eq(&self, other: &Self) -> bool {
        // Both identities are pinned for the call. K keeps neither address.
        k::gc_read_instance_equal(Arc::as_ptr(&self.0) as u64, Arc::as_ptr(&other.0) as u64)
            .unwrap()
    }
}
impl std::fmt::Debug for WorldInstance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut bytes = [0; 16];
        let n = k::gc_read_instance_debug(&mut bytes).unwrap();
        f.write_str(std::str::from_utf8(&bytes[..n as usize]).unwrap())
    }
}

pub(crate) fn tick_key(t: Tick) -> (u32, u32) {
    (
        k::gc_read_tick_key(t.0, true).unwrap(),
        k::gc_read_tick_key(t.0, false).unwrap(),
    )
}

impl Dependency {
    fn encode(self) -> [u64; 3] {
        use Dependency::*;
        match self {
            Row(c, i) => [0, c as u64, i.into()],
            Column(c) => [1, c as u64, 0],
            Resource(c) => [2, c as u64, 0],
            #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
            Look(a, b) => [3, a, b],
            Life(i) => [4, i.into(), 0],
            Lives => [5, 0, 0],
            Epoch(i) => [6, i.into(), 0],
            Tick => [7, 0, 0],
            Revision => [8, 0, 0],
            Reset => [9, 0, 0],
            Before((hi, lo)) => [10, (u64::from(hi) << 32) | u64::from(lo), 0],
        }
    }

    fn decode(words: &[u64]) -> Self {
        use Dependency::*;
        let a = words[1];
        match words[0] {
            0 => Row(usize::try_from(a).unwrap(), words[2].try_into().unwrap()),
            1 => Column(usize::try_from(a).unwrap()),
            2 => Resource(usize::try_from(a).unwrap()),
            #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
            3 => Look(a, words[2]),
            4 => Life(a.try_into().unwrap()),
            5 => Lives,
            6 => Epoch(a.try_into().unwrap()),
            7 => Tick,
            8 => Revision,
            9 => Reset,
            10 => Before(tick_key(crate::Tick(a))),
            _ => unreachable!(),
        }
    }

    pub fn kind(self) -> usize {
        k::gc_read_kind(self.encode()[0].try_into().unwrap()).unwrap() as usize
    }
    pub fn column(self) -> Option<usize> {
        let [tag, a, _] = self.encode();
        let col = k::gc_read_column(tag.try_into().unwrap(), a).unwrap();
        k::gc_read_has_column(tag.try_into().unwrap())
            .unwrap()
            .then(|| col.try_into().unwrap())
    }
}
impl Ord for Dependency {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let [t, a, b] = self.encode();
        let [u, x, y] = other.encode();
        k::gc_read_compare(t.try_into().unwrap(), a, b, u.try_into().unwrap(), x, y)
            .unwrap()
            .cmp(&0)
    }
}
impl PartialOrd for Dependency {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for Dependency {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}
impl std::fmt::Debug for Dependency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut bytes = [0; 16];
        let [tag, a, b] = self.encode();
        let tag = tag.try_into().unwrap();
        let n = k::gc_read_dependency_name(tag, &mut bytes).unwrap();
        let mut tuple = f.debug_tuple(std::str::from_utf8(&bytes[..n as usize]).unwrap());
        match k::gc_read_debug_layout(tag).unwrap() {
            0 => &mut tuple,
            1 => tuple.field(&a),
            2 => tuple.field(&a).field(&b),
            3 => tuple.field(&tick_key(crate::Tick(a))),
            _ => unreachable!(),
        }
        .finish()
    }
}

fn narrow(n: usize) -> u32 {
    n.try_into().expect("read loan within u32")
}

impl Dependencies {
    pub fn has(&self, slot: usize) -> bool {
        let window = k::gc_read_window(slot as u64).unwrap();
        let offset = window.offset as usize;
        let loan = self.own.get(offset..=offset).unwrap_or_default();
        k::gc_read_contains(self.first, loan, window.local).unwrap()
    }
    pub fn words(&self) -> impl Iterator<Item = u64> + '_ {
        std::iter::once_with(|| k::gc_read_word(self.first, &[], 0).unwrap()).chain(
            self.own
                .iter()
                .map(|word| k::gc_read_word(self.first, std::slice::from_ref(word), 1).unwrap()),
        )
    }
    pub fn contract(&mut self, own: usize, other: usize) {
        fn resize<T>(v: &mut Vec<T>, n: usize) {
            let cap =
                k::gc_read_contract(v.capacity() as u64, n as u64, usize::MAX as u64).unwrap();
            if cap == u64::MAX {
                panic!("attempt to multiply with overflow")
            }
            let cap = cap as usize;
            if cap < v.capacity() {
                v.truncate(cap);
                v.shrink_to(cap);
            }
        }
        resize(&mut self.own, own);
        resize(&mut self.other, other);
    }
    pub fn clear(&mut self) {
        let s = k::gc_read_clear().unwrap();
        self.first = s.first;
        self.own.truncate(s.words as usize);
        self.other.truncate(s.count as usize);
    }
    fn mark(&mut self, slot: usize) {
        let slot = slot as u64;
        let len = k::gc_read_words(self.own.len() as u64, slot).unwrap();
        self.own.resize(len as usize, 0);
        let window = k::gc_read_window(slot).unwrap();
        let offset = window.offset as usize;
        let loan = self.own.get_mut(offset..=offset).unwrap_or_default();
        let used = narrow(loan.len());
        let s = k::gc_read_mark(self.first, loan, used, window.local).unwrap();
        assert_eq!(s.words, used);
        self.first = s.first;
    }

    // Translate the Rust payload enum in bounded stack windows. Each full
    // window without a match requests the next one. Only the last has room
    // to append. No side allocation for transport, even on a large list.
    fn apply(&mut self, effect: k::GcReadEffect, wake: bool) {
        let mut buf = [0u64; 24];
        let mut cursor = 0;
        loop {
            let n = (self.other.len() - cursor).min(8);
            for (dst, dep) in buf.chunks_exact_mut(3).zip(&self.other[cursor..]) {
                dst.copy_from_slice(&dep.encode());
            }
            let count =
                k::gc_read_record(&mut buf, narrow(n), effect.tag, effect.a, effect.b, wake)
                    .unwrap();
            if count == u32::MAX {
                cursor += n;
                continue;
            }
            for (dst, src) in self.other[cursor..].iter_mut().zip(buf.chunks_exact(3)) {
                *dst = Dependency::decode(src);
            }
            if count as usize > n {
                self.other.push(Dependency::decode(&buf[3 * n..]));
            }
            break;
        }
    }
}

fn lookup(mut ids: impl ExactSizeIterator<Item = u64>, id: u64) -> u64 {
    let mut buf = [0u64; 32];
    let mut base = 0;
    loop {
        let n = ids.len().min(buf.len());
        for v in &mut buf[..n] {
            *v = ids.next().unwrap();
        }
        let pos = k::gc_read_lookup(&buf[..n], id).unwrap();
        if pos != u32::MAX {
            return base + u64::from(pos);
        }
        if ids.len() == 0 {
            panic!("called `Option::unwrap()` on a `None` value");
        }
        base += n as u64;
    }
}

impl Recorder<'_> {
    fn event(&self, op: u32, x: u64, y: u64, z: u64, step: u32) {
        let owner = self.owner.get();
        let e = owner.unwrap_or(Entity {
            index: 0,
            generation: 0,
        });
        #[cfg(debug_assertions)]
        let faults = self.faults;
        #[cfg(not(debug_assertions))]
        let faults = 0;
        let effect = k::gc_read_observe(
            true,
            self.active.get(),
            owner.is_some(),
            e.index,
            e.generation,
            faults,
            op,
            x,
            y,
            z,
            step,
        )
        .unwrap();
        assert_ne!(effect.target, u32::MAX, "invalid read arguments");
        let wake = k::gc_read_wake(op, effect.target).unwrap();
        if wake {
            self.wake.set(Some(crate::present::scopes::wake_due));
        }
        match effect.target {
            0 => (),
            1 => self.reads.borrow_mut().mark(effect.a.try_into().unwrap()),
            2 => self.reads.borrow_mut().apply(effect, wake),
            3 => self.outside.borrow_mut().apply(effect, wake),
            _ => unreachable!(),
        }
    }
    #[cfg(test)]
    fn row(&self, slot: usize, e: Entity) {
        self.event(17, slot as u64, e.index.into(), e.generation.into(), 0);
    }
    pub fn record(&self, dep: Dependency) {
        let [t, a, b] = dep.encode();
        self.event(16, t, a, b, 0);
    }
}
impl exact_game_store::ReadObserver for Recorder<'_> {
    fn column(&self, id: u64) {
        let slot = lookup(self.world.schema.columns.iter().map(|c| c.id), id);
        self.event(3, slot, 0, 0, 0);
    }
}
impl Drop for Recording<'_, '_> {
    fn drop(&mut self) {
        let state = k::gc_read_finish(self.0.aborted.get(), std::thread::panicking()).unwrap();
        self.0.active.set(state & 1 != 0);
        self.0.aborted.set(state & 2 != 0);
    }
}

impl<'w> Read<'w> {
    // All typed loans stay borrowed from the original provider. K chooses
    // the order, including whether a failed acquisition can be observed.
    fn access<T>(
        &self,
        op: u32,
        issue: impl FnOnce() -> T,
        note: impl FnOnce(&'w Recorder<'w>),
    ) -> T {
        match k::gc_read_access(op, self.recorder.is_some()).unwrap() {
            0 => issue(),
            1 => {
                note(self.recorder.unwrap());
                issue()
            }
            2 => {
                let v = issue();
                note(self.recorder.unwrap());
                v
            }
            _ => unreachable!(),
        }
    }

    fn component<C: Stored, T>(
        &self,
        op: u32,
        entity: Option<Entity>,
        issue: impl FnOnce() -> T,
    ) -> T {
        self.access(op, issue, |r| {
            let e = entity.unwrap_or(Entity {
                index: 0,
                generation: 0,
            });
            r.event(
                op,
                self.world.store.slot::<C>() as u64,
                e.index.into(),
                e.generation.into(),
                0,
            );
        })
    }

    pub(crate) fn record(&self, dep: Dependency) {
        self.access(16, || (), |r| r.record(dep))
    }
    pub(crate) fn column<C: Stored>(&self) {
        self.component::<C, _>(14, None, || ());
    }
    pub(crate) fn row<C: Stored>(&self, e: Entity) {
        self.component::<C, _>(17, Some(e), || ());
    }

    // Keep track_caller provider calls directly in their public methods.
    fn notice(self, op: u32, note: impl Fn(&'w Recorder<'w>) + 'w) -> impl Fn(u32) + 'w {
        let when = k::gc_read_access(op, self.recorder.is_some()).unwrap();
        move |phase| {
            if when == phase {
                note(self.recorder.unwrap());
            }
        }
    }
    fn row_notice<C: Stored>(self, op: u32, e: Entity) -> impl Fn(u32) + 'w {
        self.notice(op, move |r| {
            r.event(
                op,
                self.world.store.slot::<C>() as u64,
                e.index.into(),
                e.generation.into(),
                0,
            )
        })
    }

    #[track_caller]
    pub fn get<C: Stored>(&self, e: Entity) -> Option<Ref<'w, C>> {
        let note = self.row_notice::<C>(0, e);
        note(1);
        let value = self.world.store.get(e);
        note(2);
        value
    }
    #[track_caller]
    pub fn require<C: Stored>(&self, e: Entity) -> Ref<'w, C> {
        let note = self.row_notice::<C>(1, e);
        note(1);
        let value = self.world.store.get::<C>(e);
        let status =
            k::gc_read_required(value.is_some(), value.is_none() && self.world.alive(e)).unwrap();
        if status == 0 {
            note(2);
            return value.unwrap();
        }
        #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
        exact_game_data::refusal::column_missing(C::INDEX);
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        {
            let mut bytes = [0; 26];
            let n = k::gc_read_absence(status, &mut bytes).unwrap();
            let state = std::str::from_utf8(&bytes[..n as usize]).unwrap();
            panic!("entity {e} {state} `{}`", std::any::type_name::<C>())
        }
    }
    #[track_caller]
    pub fn query<Q: Reads>(&self) -> Query<'w, Q> {
        if k::gc_read_query(self.recorder.is_some()).unwrap() {
            self.world.store.observed_query(self.recorder.unwrap())
        } else {
            self.world.store.query()
        }
    }
    #[track_caller]
    pub fn resource<R: Resource>(&self) -> Res<'w, R> {
        let this = *self;
        let note = self.notice(4, move |r| {
            let slot = lookup(this.world.schema.resources.iter().map(|r| r.id), R::ID);
            r.event(4, slot, 0, 0, 0);
        });
        note(1);
        let value = self.world.resources.get();
        note(2);
        value
    }
    pub fn tick(&self) -> Tick {
        self.access(5, || self.world.tick(), |r| r.event(5, 0, 0, 0, 0))
    }
    pub fn before(&self, t: Tick) -> bool {
        let now = self.world.tick().0;
        self.access(
            6,
            || k::gc_read_before(now, t.0).unwrap(),
            |r| r.event(6, now, t.0, 0, 0),
        )
    }
    pub fn world_instance(&self) -> &'w WorldInstance {
        let cell = &self.world.instance;
        if k::gc_read_instance_needed(cell.get().is_some()).unwrap() {
            cell.set(WorldInstance(Arc::new(()))).unwrap();
        }
        cell.get().unwrap()
    }
    pub fn hz(&self) -> u32 {
        k::gc_read_hz(self.world.hz()).unwrap()
    }
    pub fn dt(&self) -> f32 {
        k::gc_read_dt(self.world.hz()).unwrap()
    }
    pub fn alive(&self, e: Entity) -> bool {
        self.access(
            7,
            || self.world.alive(e),
            |r| r.event(7, e.index.into(), e.generation.into(), 0, 0),
        )
    }
    pub fn has<C: Stored>(&self, e: Entity) -> bool {
        self.component::<C, _>(2, Some(e), || self.world.has::<C>(e))
    }
    pub fn len(&self) -> usize {
        self.access(8, || self.world.len(), |r| r.event(8, 0, 0, 0, 0))
    }
    pub fn is_empty(&self) -> bool {
        self.access(9, || self.world.is_empty(), |r| r.event(9, 0, 0, 0, 0))
    }
    pub fn revision(&self) -> Revision {
        self.access(
            10,
            || marks(self.world, &self.world.key).revision(),
            |r| r.event(10, 0, 0, 0, 0),
        )
    }
    pub fn changed<C: Stored>(&self, since: Revision) -> impl Iterator<Item = Entity> + 'w {
        self.component::<C, _>(11, None, || {
            marks(self.world, &self.world.key).changed::<C>(since)
        })
    }
    pub fn marked<C: Stored>(&self, since: Revision) -> impl Iterator<Item = (u32, bool)> + 'w {
        self.component::<C, _>(12, None, || self.world.store.marked_presence::<C>(since))
    }
    pub fn changed_pages<C: Stored>(
        &self,
        since: Revision,
    ) -> impl Iterator<Item = (usize, Range<usize>)> + 'w {
        self.component::<C, _>(13, None, || {
            marks(self.world, &self.world.key).changed_pages::<C>(since)
        })
    }
    pub fn changed_subtrees(&self, since: Revision) -> Vec<Entity> {
        self.access(
            15,
            || marks(self.world, &self.world.key).changed_subtrees(since),
            |r| {
                let s = &self.world.store;
                let pose = s.slot::<crate::WorldPose>() as u64;
                let member = s.slot::<crate::hier::InHierarchy>() as u64;
                let links = s.slot::<crate::hier::Links>() as u64;
                for step in 0..k::gc_read_steps(15).unwrap() {
                    r.event(15, pose, member, links, step);
                }
            },
        )
    }
    #[track_caller]
    pub fn pages<C: Stored>(&self) -> Pages<'w, C> {
        let this = *self;
        let note = self.notice(14, move |r| {
            r.event(14, this.world.store.slot::<C>() as u64, 0, 0, 0)
        });
        note(1);
        let value = marks(self.world, &self.world.key).pages();
        note(2);
        value
    }
}
