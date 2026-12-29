#[derive(Clone, Copy, Default)]
struct Slot {
    key: u64,
    value: u64,
    used: bool,
}

struct Table {
    slots: Vec<Slot>, // a power of two of them, at most half are used
    count: usize,
}

// the slot with this key, or the free one where it belongs
fn slot_of(slots: &[Slot], key: u64) -> usize {
    let mask = slots.len() - 1;
    let mut at = (key.wrapping_mul(0x9e3779b97f4a7c15) >> 32) as usize & mask;
    while slots[at].used && slots[at].key != key {
        at = (at + 1) & mask;
    }
    at
}

impl Table {
    fn new() -> Table {
        Table { slots: vec![Slot::default(); 16], count: 0 }
    }

    fn grow(&mut self) {
        let mut bigger = vec![Slot::default(); self.slots.len() * 2];
        for slot in &self.slots {
            if slot.used {
                let at = slot_of(&bigger, slot.key);
                bigger[at] = *slot;
            }
        }
        self.slots = bigger;
    }

    fn put(&mut self, key: u64, value: u64) {
        if (self.count + 1) * 2 > self.slots.len() {
            self.grow();
        }
        let at = slot_of(&self.slots, key);
        let slot = &mut self.slots[at];
        if !slot.used {
            self.count += 1;
        }
        *slot = Slot { key, value, used: true };
    }

    fn get(&self, key: u64) -> Option<u64> {
        let slot = &self.slots[slot_of(&self.slots, key)];
        if slot.used { Some(slot.value) } else { None }
    }
}

pub fn table(keys: &[u64], values: &[u64], asked: &[u64], missing: &mut u32) -> u64 {
    assert_eq!(keys.len(), values.len());
    let mut t = Table::new();
    for i in 0..keys.len() {
        t.put(keys[i], values[i]);
    }
    let mut total: u64 = 0;
    *missing = 0;
    for &key in asked {
        match t.get(key) {
            Some(value) => total = total.wrapping_add(value),
            None => *missing += 1,
        }
    }
    total
}
