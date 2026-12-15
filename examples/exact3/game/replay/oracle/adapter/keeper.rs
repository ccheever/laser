use exact_game_core::{Checkpoint, Tick};
use grbindings::ffi as k;

// The two host allocations are backing storage and opaque core objects.
// No order, admission, growth or recycling decisions are made here.
pub(crate) struct Keeper {
    state: k::GrKeeperState,
    store: Vec<u64>,
    objects: Vec<Option<Checkpoint>>,
    pub(crate) thins: bool,
}
impl Keeper {
    pub(crate) fn new(start: Tick, first: Checkpoint, spacing: u64, cap: usize) -> Self {
        let state = k::gr_keeper_new(start.0, spacing, cap.try_into().unwrap()).unwrap();
        let mut keeper = Self {
            store: vec![0; state.need as usize],
            objects: Vec::new(),
            thins: state.thins != 0,
            state,
        };
        keeper.keep(0, start, first);
        keeper
    }
    pub(crate) fn due(&self, tick: Tick) -> bool {
        k::gr_due(&self.state, tick.0).unwrap()
    }
    pub(crate) fn find(&self, tick: Tick) -> Result<u32, u32> {
        let result = k::gr_find(&self.store, &self.state, tick.0).unwrap();
        if result >> 32 == 0 {
            Ok(result as u32)
        } else {
            Err(result as u32)
        }
    }
    pub(crate) fn len(&self) -> u32 {
        self.state.size
    }
    pub(crate) fn spacing(&self) -> u64 {
        self.state.spacing
    }
    pub(crate) fn ticks(&self) -> impl Iterator<Item = Tick> + '_ {
        (0..self.len()).map(|i| Tick(k::gr_pin(&self.store, i, false).unwrap().tick))
    }
    pub(crate) fn get(&self, i: u32) -> (Tick, &Checkpoint) {
        let p = k::gr_pin(&self.store, i, false).unwrap();
        (
            Tick(p.tick),
            self.objects[p.slot as usize].as_ref().unwrap(),
        )
    }
    pub(crate) fn last(&self) -> (Tick, &Checkpoint) {
        self.get(self.len() - 1)
    }
    pub(crate) fn before(&self, target: Tick) -> (Tick, &Checkpoint) {
        self.get(k::gr_before(&self.store, &self.state, target.0).unwrap())
    }
    pub(crate) fn replace(&mut self, index: u32, object: Checkpoint) {
        let slot = k::gr_pin(&self.store, index, false).unwrap().slot;
        self.objects[slot as usize] = Some(object);
    }
    fn drop_retired(&mut self, old: u32) {
        for i in self.len()..old {
            let slot = k::gr_pin(&self.store, i, true).unwrap().slot;
            drop(self.objects[slot as usize].take().unwrap());
        }
    }
    pub(crate) fn release(&mut self) {
        let old = self.len();
        self.state = k::gr_release(&mut self.store, &self.state).unwrap();
        self.drop_retired(old);
    }
    pub(crate) fn keep(&mut self, _at: u32, tick: Tick, checkpoint: Checkpoint) {
        let old = self.len();
        loop {
            self.state = k::gr_keep(&mut self.store, &self.state, tick.0, self.thins).unwrap();
            if self.state.need == 0 {
                break;
            }
            self.store.resize(self.state.need as usize, 0);
        }
        self.objects
            .resize_with(self.state.allocated as usize, || None);
        let slot = self.state.assigned;
        assert!(self.objects[slot as usize].replace(checkpoint).is_none());
        self.drop_retired(old + 1);
    }
    pub(crate) fn offer(&mut self, tick: Tick, checkpoint: impl FnOnce() -> Checkpoint) {
        let at = k::gr_offer(&self.store, &self.state, tick.0).unwrap();
        if at != u32::MAX {
            self.keep(at, tick, checkpoint());
        }
    }
}
