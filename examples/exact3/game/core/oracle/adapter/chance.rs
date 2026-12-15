use crate::gc;
use exact_game_store::Entity;

pub trait RollKey {
    fn words(&self) -> [u64; 2];
}

fn unpack(key: gc::GcRollKey) -> [u64; 2] {
    [key.kind, key.value]
}

impl RollKey for Entity {
    fn words(&self) -> [u64; 2] {
        unpack(gc::gc_entity_words(self.index, self.generation).unwrap())
    }
}

impl RollKey for u64 {
    fn words(&self) -> [u64; 2] {
        unpack(gc::gc_roll_key_words_u64(*self).unwrap())
    }
}

impl RollKey for &str {
    fn words(&self) -> [u64; 2] {
        unpack(gc::gc_name_words(self.as_bytes()).unwrap())
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(
    seed: u64,
    now: u64,
    at: u64,
    key: [u64; 2],
    index: u32,
    explicit: bool,
    numbered: bool,
    fault: bool,
    purpose: &str,
) -> u64 {
    let v = gc::gc_clock_draw(
        seed,
        now,
        at,
        key[0],
        key[1],
        index,
        explicit,
        numbered,
        fault,
        purpose.as_bytes(),
    )
    .unwrap();
    assert_eq!(v.status, 0);
    v.draw
}
