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
            0 => Row(a as usize, words[2] as u32),
            1 => Column(a as usize),
            2 => Resource(a as usize),
            3 => Look(a, words[2]),
            4 => Life(a as u32),
            5 => Lives,
            6 => Epoch(a as u32),
            7 => Tick,
            8 => Revision,
            9 => Reset,
            10 => Before(tick_key(crate::Tick(a))),
            _ => unreachable!(),
        }
    }

    pub fn kind(self) -> usize {
        k::gc_read_kind(self.encode()[0] as u32).unwrap() as usize
    }
    pub fn column(self) -> Option<usize> {
        let [tag, a, _] = self.encode();
        let col = k::gc_read_column(tag as u32, a).unwrap();
        (col != u64::MAX).then_some(col as usize)
    }
}
impl Ord for Dependency {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let [t, a, b] = self.encode();
        let [u, x, y] = other.encode();
        k::gc_read_compare(t as u32, a, b, u as u32, x, y)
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
        let n = k::gc_read_dependency_name(self.encode()[0] as u32, &mut bytes).unwrap();
        let mut tuple = f.debug_tuple(std::str::from_utf8(&bytes[..n as usize]).unwrap());
        use Dependency::*;
        match self {
            Row(i, j) => tuple.field(i).field(j),
            Column(i) | Resource(i) => tuple.field(i),
            Look(i, j) => tuple.field(i).field(j),
            Life(i) | Epoch(i) => tuple.field(i),
            Before(t) => tuple.field(t),
            _ => &mut tuple,
        }
        .finish()
    }
}

fn narrow(n: usize) -> u32 {
    n.try_into().expect("read loan within u32")
}

impl Dependencies {
    pub fn has(&self, slot: usize) -> bool {
        k::gc_read_contains(self.first, &self.own, narrow(slot)).unwrap()
    }
    pub fn words(&self) -> impl Iterator<Item = u64> + '_ {
        (0..=narrow(self.own.len())).map(|i| k::gc_read_word(self.first, &self.own, i).unwrap())
    }
    pub fn contract(&mut self, own: usize, other: usize) {
        fn resize<T>(v: &mut Vec<T>, n: usize) {
            let cap = k::gc_read_contract(narrow(v.capacity()), narrow(n)).unwrap() as usize;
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
    fn mark(&mut self, slot: u32) {
        let used = narrow(self.own.len());
        self.own
            .resize(k::gc_read_words(used, slot).unwrap() as usize, 0);
        let s = k::gc_read_mark(self.first, &mut self.own, used, slot).unwrap();
        assert_eq!(s.words as usize, self.own.len());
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
    while ids.len() != 0 {
        let n = ids.len().min(buf.len());
        for v in &mut buf[..n] {
            *v = ids.next().unwrap();
        }
        let pos = k::gc_read_lookup(&buf[..n], id).unwrap();
        if pos != u32::MAX {
            return base + u64::from(pos);
        }
        base += n as u64;
    }
    panic!("missing schema registration")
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
        let wake = k::gc_read_wake(op, effect.target).unwrap();
        if wake {
            self.wake.set(Some(crate::present::scopes::wake_due));
        }
        match effect.target {
            0 => (),
            1 => self.reads.borrow_mut().mark(effect.a as u32),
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
    fn observer(&self) -> Option<&'w Recorder<'w>> {
        k::gc_read_query(self.recorder.is_some())
            .unwrap()
            .then(|| self.recorder.unwrap())
    }
    fn event(&self, op: u32, x: u64, y: u64) {
        if let Some(r) = self.observer() {
            r.event(op, x, y, 0, 0);
        }
    }
    fn component<C: Stored>(&self, op: u32, entity: Option<Entity>) {
        if let Some(r) = self.observer() {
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
        }
    }
    pub(crate) fn record(&self, dep: Dependency) {
        if let Some(r) = self.observer() {
            r.record(dep);
        }
    }
    pub(crate) fn column<C: Stored>(&self) {
        self.component::<C>(14, None);
    }
    pub(crate) fn row<C: Stored>(&self, e: Entity) {
        self.component::<C>(17, Some(e));
    }

    #[track_caller]
    pub fn get<C: Stored>(&self, e: Entity) -> Option<Ref<'w, C>> {
        self.component::<C>(0, Some(e));
        self.world.store.get(e)
    }
    #[track_caller]
    pub fn require<C: Stored>(&self, e: Entity) -> Ref<'w, C> {
        self.component::<C>(1, Some(e));
        self.world.store.require(e)
    }
    #[track_caller]
    pub fn query<Q: Reads>(&self) -> Query<'w, Q> {
        match self.observer() {
            Some(r) => self.world.store.observed_query(r),
            None => self.world.store.query(),
        }
    }
    #[track_caller]
    pub fn resource<R: Resource>(&self) -> Res<'w, R> {
        let v = self.world.resources.get();
        if let Some(r) = self.observer() {
            let slot = lookup(self.world.schema.resources.iter().map(|r| r.id), R::ID);
            r.event(4, slot, 0, 0, 0);
        }
        v
    }
    pub fn tick(&self) -> Tick {
        self.event(5, 0, 0);
        self.world.tick()
    }
    pub fn before(&self, t: Tick) -> bool {
        let now = self.world.tick().0;
        self.event(6, now, t.0);
        k::gc_read_before(now, t.0).unwrap()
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
        self.event(7, e.index.into(), e.generation.into());
        self.world.alive(e)
    }
    pub fn has<C: Stored>(&self, e: Entity) -> bool {
        self.component::<C>(2, Some(e));
        self.world.has::<C>(e)
    }
    pub fn len(&self) -> usize {
        self.event(8, 0, 0);
        self.world.len()
    }
    pub fn is_empty(&self) -> bool {
        self.event(9, 0, 0);
        self.world.is_empty()
    }
    pub fn revision(&self) -> Revision {
        self.event(10, 0, 0);
        marks(self.world, &self.world.key).revision()
    }
    pub fn changed<C: Stored>(&self, since: Revision) -> impl Iterator<Item = Entity> + 'w {
        self.component::<C>(11, None);
        marks(self.world, &self.world.key).changed::<C>(since)
    }
    pub fn marked<C: Stored>(&self, since: Revision) -> impl Iterator<Item = (u32, bool)> + 'w {
        self.component::<C>(12, None);
        self.world.store.marked_presence::<C>(since)
    }
    pub fn changed_pages<C: Stored>(
        &self,
        since: Revision,
    ) -> impl Iterator<Item = (usize, Range<usize>)> + 'w {
        self.component::<C>(13, None);
        marks(self.world, &self.world.key).changed_pages::<C>(since)
    }
    pub fn changed_subtrees(&self, since: Revision) -> Vec<Entity> {
        if let Some(r) = self.observer() {
            let s = &self.world.store;
            for step in 0..k::gc_read_steps(15).unwrap() {
                r.event(
                    15,
                    s.slot::<crate::WorldPose>() as u64,
                    s.slot::<crate::hier::InHierarchy>() as u64,
                    s.slot::<crate::hier::Links>() as u64,
                    step,
                );
            }
        }
        marks(self.world, &self.world.key).changed_subtrees(since)
    }
    #[track_caller]
    pub fn pages<C: Stored>(&self) -> Pages<'w, C> {
        self.component::<C>(14, None);
        marks(self.world, &self.world.key).pages()
    }
}
