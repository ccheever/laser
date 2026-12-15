use exact_game_core::{Checkpoint, Tick};
use grbindings::pins::host::Session;
use std::cell::RefCell;

pub(crate) struct Keeper {
    pub(crate) list: Vec<(Tick, Checkpoint)>,
    pub(crate) spacing: u64,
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
            list: vec![(start, first)],
            spacing,
            thins: true,
            pins: RefCell::new(pins),
        }
    }
    pub(crate) fn due(&self, tick: Tick) -> bool {
        self.pins.borrow_mut().due(0, tick.0).unwrap()
    }
    pub(crate) fn find(&self, tick: Tick) -> Result<usize, usize> {
        let mut pins = self.pins.borrow_mut();
        let i = pins.find(0, tick.0).unwrap();
        if i < pins.size_pins(0).unwrap() && pins.pin(0, i).unwrap() == tick.0 {
            Ok(i as usize)
        } else {
            Err(i as usize)
        }
    }
    pub(crate) fn before(&self, target: Tick) -> &(Tick, Checkpoint) {
        &self.list[self.pins.borrow_mut().before(0, target.0).unwrap() as usize]
    }
    pub(crate) fn release(&mut self) {
        let pins = self.pins.get_mut();
        assert!(pins.release(0).unwrap());
        self.list.truncate(pins.size_pins(0).unwrap() as usize);
    }
    pub(crate) fn keep(&mut self, at: usize, tick: Tick, checkpoint: Checkpoint) {
        let pins = self.pins.get_mut();
        assert!(pins.keep(0, tick.0, self.thins).unwrap());
        self.list.insert(at, (tick, checkpoint));
        self.spacing = pins.spacing(0).unwrap();
        let n = pins.size_pins(0).unwrap();
        if self.list.len() != n as usize {
            let mut next = 0;
            self.list.retain(|(t, _)| {
                let retained = next < n && pins.pin(0, next).unwrap() == t.0;
                next += u32::from(retained);
                retained
            });
            assert_eq!(next, n);
        }
    }
    pub(crate) fn offer(&mut self, tick: Tick, checkpoint: impl FnOnce() -> Checkpoint) {
        let at = self.pins.get_mut().offer(0, tick.0).unwrap();
        if at != u32::MAX {
            self.keep(at as usize, tick, checkpoint());
        }
    }
}
