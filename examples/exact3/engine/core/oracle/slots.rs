use super::draw;
use exact_core::{
    slot::{PagedColumn, SlotId, PAGE_SIZE, SLOT_LIMIT},
    CoreFault, CoreSession,
};

// Read, insert, remove. Record both the result and a fresh lookup.
pub fn columns() {
    let mut column = PagedColumn::<u64>::default();
    let mut bytes = vec![];
    let mut op = |code: u8, slot: u32, generation: u32, v: u64| {
        let id = SlotId { slot, generation };
        let (status, result) = match code {
            0 => (0, column.get(id).copied()),
            1 => (
                match column.insert(id, v) {
                    Ok(()) => 0,
                    Err(CoreFault::StaleSlot) => 17,
                    Err(CoreFault::AllocationRefused) => 11,
                    Err(e) => panic!("{e:?}"),
                },
                None,
            ),
            2 => (0, column.remove(id)),
            _ => unreachable!(),
        };
        let now = column.get(id).copied();
        bytes.extend([code, status, result.is_some() as u8, now.is_some() as u8]);
        bytes.extend(slot.to_le_bytes());
        bytes.extend(generation.to_le_bytes());
        for x in [v, result.unwrap_or_default(), now.unwrap_or_default()] {
            bytes.extend(x.to_le_bytes());
        }
    };
    // slot_identity::pages_preserve_addresses_and_require_membership_and_generation.
    for slot in [0, 1, 2, PAGE_SIZE as u32, SLOT_LIMIT - 1] {
        op(1, slot, 8, slot as u64);
    }
    for (code, slot, g, v) in [
        (0, 2, 8, 0),
        (2, 1, 8, 0),
        (0, 2, 8, 0),
        (0, 1, 8, 0),
        (0, u32::MAX, 8, 0),
        (1, SLOT_LIMIT, 8, 5),
        (0, 2, 7, 0),
        (2, 2, 7, 0),
        (1, 2, 7, 9),
        (0, 2, 8, 0),
        (1, 63, u32::MAX, u64::MAX),
    ] {
        op(code, slot, g, v);
    }
    let mut seed = 0x5bead;
    for _ in 0..2048 {
        let code = (draw(&mut seed) % 3) as u8;
        let slot = draw(&mut seed) % 138;
        let g = draw(&mut seed) % 3;
        let v = (draw(&mut seed) as u64) << 32 | draw(&mut seed) as u64;
        op(code, slot, g, v);
    }
    println!("Rust column {}", bytes.len() / 36);
    std::fs::write("columns.bin", bytes).unwrap();
}

#[derive(Default)]
struct Log(Vec<u8>, String);
impl Log {
    fn emit(&mut self, s: &CoreSession, code: u8, id: SlotId, epoch: u64, mount: u32, number: u32) {
        self.0.push(code);
        self.0.extend(id.slot.to_le_bytes());
        self.0.extend(id.generation.to_le_bytes());
        self.0.extend(epoch.to_le_bytes());
        self.0.extend(mount.to_le_bytes());
        self.0.extend(number.to_le_bytes());
        #[cfg(debug_assertions)]
        {
            let step = self.0.len() / 25;
            if step <= 16 || step % 32 == 0 || code == 5 || step == 654 {
                self.1.push_str(&format!("step {step}\n"));
                self.1.push_str(&s.slot_image());
            }
        }
        #[cfg(not(debug_assertions))]
        let _ = s;
    }
    fn create(&mut self, s: &mut CoreSession, text: &str) -> SlotId {
        let id = s.turn(|t| t.create_text(text)).unwrap();
        let node = s.reader().get(id).unwrap();
        self.emit(s, 1, id, 0, node.mount_generation, node.number);
        id
    }
    fn remove(&mut self, s: &mut CoreSession, id: SlotId, visible: bool) {
        s.turn(|t| t.remove(id)).unwrap();
        assert!(s.reader().get(id).is_none());
        self.emit(s, if visible { 2 } else { 3 }, id, s.reader().epoch(), 0, 0);
    }
    fn ack(&mut self, s: &mut CoreSession, epoch: u64) {
        s.acknowledge(epoch).unwrap();
        self.emit(s, 4, SlotId::initial(0), epoch, 0, 0);
    }
    fn cancel(&mut self, s: &mut CoreSession) {
        let mut got = None;
        let result = s.turn::<()>(|t| {
            got = Some(t.create_text("aborted")?);
            Err(CoreFault::OutOfBounds)
        });
        let id = got.unwrap();
        assert!(result.is_err() && s.reader().get(id).is_none());
        self.emit(s, 5, id, 0, 0, 0);
    }
}
pub fn session() {
    let mut log = Log::default();
    let mut s = CoreSession::new(2);
    log.cancel(&mut s);
    let a = log.create(&mut s, "a");
    let prefix = s.take_revision().unwrap();
    log.remove(&mut s, a, true);
    let b = log.create(&mut s, "b");
    log.ack(&mut s, prefix.epoch);
    log.create(&mut s, "c");
    let removal = s.take_revision().unwrap();
    log.remove(&mut s, b, true);
    assert_eq!(s.acknowledge(removal.epoch + 1), Err(CoreFault::StaleBase));
    log.ack(&mut s, removal.epoch);
    log.create(&mut s, "reused a");
    log.create(&mut s, "other");
    let epoch = s.take_revision().unwrap().epoch;
    log.ack(&mut s, epoch);
    log.create(&mut s, "reused b");
    s = CoreSession::new(3);
    log.emit(&s, 0, SlotId::initial(0), 0, 0, 0);
    for _ in 0..100 {
        let id = log.create(&mut s, "temporary");
        log.remove(&mut s, id, false);
        assert!(s.take_revision().is_none());
    }
    let mut seed = 0x3cde5;
    for _ in 0..3 {
        let mut live: Vec<_> = (0..72).map(|_| log.create(&mut s, "item")).collect();
        let prefix = s.take_revision().unwrap();
        for _ in 0..36 {
            let i = draw(&mut seed) as usize % live.len();
            log.remove(&mut s, live.swap_remove(i), true);
        }
        log.ack(&mut s, prefix.epoch);
        for id in live {
            log.remove(&mut s, id, true);
        }
        let epoch = s.take_revision().unwrap().epoch;
        log.ack(&mut s, epoch);
        log.cancel(&mut s);
    }
    println!("Rust session slot operations {}", log.0.len() / 25);
    if cfg!(debug_assertions) {
        std::fs::write("slots-debug.bin", log.0).unwrap();
        std::fs::write("slot_images.txt", log.1).unwrap();
    } else {
        assert_eq!(std::fs::read("slots-debug.bin").unwrap(), log.0);
        std::fs::write("slots.bin", log.0).unwrap();
    }
}
