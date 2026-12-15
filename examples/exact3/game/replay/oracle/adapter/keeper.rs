use exact_game_core::{Checkpoint, Tick};
use grbindings::pins::host::Session;
use std::cell::RefCell;

// The host table holds only opaque Rust core objects. No tick or ordering
// information survives here. K assigns and recycles every slot.
pub(crate) struct Keeper {
    objects: Vec<Option<Checkpoint>>,
    pub(crate) thins: bool,
    pins: RefCell<Session>,
}
impl Keeper {
    pub(crate) fn new(start: Tick, first: Checkpoint, spacing: u64, cap: usize) -> Self {
        let mut pins = Session::new(1).unwrap();
        pins.create(0).unwrap();
        assert!(pins
            .begin(0, start.0, spacing, cap.try_into().unwrap())
            .unwrap());
        Self {
            objects: vec![Some(first)],
            thins: true,
            pins: RefCell::new(pins),
        }
    }
    pub(crate) fn due(&self, tick: Tick) -> bool {
        self.pins.borrow_mut().due(0, tick.0).unwrap()
    }
    pub(crate) fn find(&self, tick: Tick) -> Result<u32, u32> {
        let result = self.pins.borrow_mut().find(0, tick.0).unwrap();
        if result >> 32 == 0 {
            Ok(result as u32)
        } else {
            Err(result as u32)
        }
    }
    pub(crate) fn len(&self) -> u32 {
        self.pins.borrow_mut().size_pins(0).unwrap()
    }
    pub(crate) fn spacing(&self) -> u64 {
        self.pins.borrow_mut().spacing(0).unwrap()
    }
    pub(crate) fn ticks(&self) -> impl Iterator<Item = Tick> + '_ {
        (0..self.len()).map(|i| Tick(self.pins.borrow_mut().pin(0, i).unwrap()))
    }
    pub(crate) fn get(&self, i: u32) -> (Tick, &Checkpoint) {
        let mut pins = self.pins.borrow_mut();
        let index = pins.handle(0, i).unwrap() as usize;
        (
            Tick(pins.pin(0, i).unwrap()),
            self.objects[index].as_ref().unwrap(),
        )
    }
    pub(crate) fn last(&self) -> (Tick, &Checkpoint) {
        self.get(self.len() - 1)
    }
    pub(crate) fn before(&self, target: Tick) -> (Tick, &Checkpoint) {
        let i = self.pins.borrow_mut().before(0, target.0).unwrap();
        self.get(i)
    }
    pub(crate) fn replace(&mut self, index: u32, object: Checkpoint) {
        let slot = self.pins.get_mut().handle(0, index).unwrap() as usize;
        self.objects[slot] = Some(object);
    }
    fn drop_retired(&mut self, old: u32) {
        for i in self.len()..old {
            let slot = self.pins.get_mut().retired(0, i).unwrap() as usize;
            drop(self.objects[slot].take().unwrap());
        }
    }
    pub(crate) fn release(&mut self) {
        let old = self.len();
        assert!(self.pins.get_mut().release(0).unwrap());
        self.drop_retired(old);
    }
    pub(crate) fn keep(&mut self, _at: u32, tick: Tick, checkpoint: Checkpoint) {
        let old = self.len();
        let slot = self.pins.get_mut().keep(0, tick.0, self.thins).unwrap();
        assert_ne!(slot, u32::MAX);
        if slot as usize == self.objects.len() {
            self.objects.push(None);
        }
        assert!(self.objects[slot as usize].replace(checkpoint).is_none());
        self.drop_retired(old + 1);
    }
    pub(crate) fn offer(&mut self, tick: Tick, checkpoint: impl FnOnce() -> Checkpoint) {
        let at = self.pins.get_mut().offer(0, tick.0).unwrap();
        if at != u32::MAX {
            self.keep(at, tick, checkpoint());
        }
    }
}
