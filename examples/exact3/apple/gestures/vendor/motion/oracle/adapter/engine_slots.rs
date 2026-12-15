//! Borrowed Slot projections for the original engine. Keys, insertion
//! positions, sparse identities, growth and release come from K.
use super::{Property, Slot, Value};
use laser_motion as k;
type Key = (u64, Property);
#[derive(Debug)]
pub(super) struct Slots {
    held: Vec<u64>,
    entries: Vec<u64>,
    meta: [u32; 3],
    payload: Vec<Slot>,
    zero: Slot,
    one: Slot,
}
impl Default for Slots {
    fn default() -> Self {
        Self {
            held: Vec::new(),
            entries: Vec::new(),
            meta: [0; 3],
            payload: Vec::new(),
            zero: Slot::settled(Value::ZERO),
            one: Slot::settled(Value::scalar(1.)),
        }
    }
}
fn unpack(result: u64) -> (u32, usize) {
    ((result >> 32) as u32, result as u32 as usize)
}
impl Slots {
    pub(super) fn held(&self, node: u64) -> u32 {
        k::motion_engine_slots_held(node, &self.held, self.meta[0]).unwrap()
    }
    pub(super) fn contains_key(&self, key: &Key) -> bool {
        k::motion_engine_slots_contains_key(key.0, key.1 as u32, &self.held, self.meta[0]).unwrap()
    }
    fn position(&self, key: &Key) -> (u32, usize) {
        unpack(
            k::motion_engine_slots_get(key.0, key.1 as u32, &self.held, &self.entries, &self.meta)
                .unwrap(),
        )
    }
    pub(super) fn get(&self, key: &Key) -> Option<&Slot> {
        match self.position(key) {
            (0, _) => None,
            (1, i) => Some(&self.payload[i]),
            (2, _) => Some(&self.zero),
            (3, _) => Some(&self.one),
            _ => unreachable!(),
        }
    }
    fn grow(&mut self, tag: u32, size: usize) {
        assert_ne!(size, u32::MAX as usize);
        match tag {
            9 => self.held.resize(2 * size, 0),
            10 => {
                self.entries.resize(2 * size, 0);
                self.payload.reserve_exact(size - self.payload.len());
            }
            _ => unreachable!(),
        }
    }
    pub(super) fn get_mut(&mut self, key: &Key) -> Option<&mut Slot> {
        loop {
            let (tag, i) = unpack(
                k::motion_engine_slots_get_mut(
                    key.0,
                    key.1 as u32,
                    &self.held,
                    &mut self.entries,
                    &mut self.meta,
                )
                .unwrap(),
            );
            match tag {
                0 => return None,
                1 => (),
                7 => self.payload.insert(i, self.zero.clone()),
                8 => self.payload.insert(i, self.one.clone()),
                10 => {
                    self.grow(tag, i);
                    continue;
                }
                _ => unreachable!(),
            }
            return Some(&mut self.payload[i]);
        }
    }
    pub(super) fn insert(&mut self, key: Key, slot: Slot) {
        loop {
            let (tag, i) = unpack(
                k::motion_engine_slots_insert(
                    key.0,
                    key.1 as u32,
                    &slot.target.to_k(),
                    slot.live.is_some(),
                    &mut self.held,
                    &mut self.entries,
                    &mut self.meta,
                )
                .unwrap(),
            );
            match tag {
                0 => (),
                4 => self.payload.insert(i, slot),
                5 => self.payload[i] = slot,
                6 => {
                    self.payload.remove(i);
                }
                9 | 10 => {
                    self.grow(tag, i);
                    continue;
                }
                _ => unreachable!(),
            }
            return;
        }
    }
    pub(super) fn remove(&mut self, key: &Key) -> Option<Slot> {
        match unpack(
            k::motion_engine_slots_remove(
                key.0,
                key.1 as u32,
                &mut self.held,
                &mut self.entries,
                &mut self.meta,
            )
            .unwrap(),
        ) {
            (0, _) => None,
            (1, i) => Some(self.payload.remove(i)),
            (2, _) => Some(self.zero.clone()),
            (3, _) => Some(self.one.clone()),
            _ => unreachable!(),
        }
    }
    fn return_slot(&mut self, i: usize) {
        let slot = &self.payload[i];
        if k::motion_engine_slots_compact(
            i as u32,
            &slot.target.to_k(),
            slot.live.is_some(),
            &mut self.entries,
            &mut self.meta,
        )
        .unwrap()
        {
            self.payload.remove(i);
        }
    }
    pub(super) fn compact(&mut self, key: &Key) {
        if let (1, i) = self.position(key) {
            self.return_slot(i);
        }
    }
    pub(super) fn remove_node(&mut self, node: u64) {
        let span = k::motion_engine_slots_remove_node(
            node,
            &mut self.held,
            &mut self.entries,
            &mut self.meta,
        )
        .unwrap();
        self.payload
            .drain(span.first as usize..(span.first + span.count) as usize);
    }
    pub(super) fn entries(&self) -> impl Iterator<Item = &Slot> {
        self.payload.iter()
    }
    pub(super) fn trim(&mut self) {
        for i in (0..self.payload.len()).rev() {
            self.return_slot(i);
        }
        for (index, mem) in [&mut self.held, &mut self.entries].into_iter().enumerate() {
            let cap = (mem.len() / 2) as u32;
            let request = k::motion_engine_slots_trim(self.meta[index], cap).unwrap();
            if request != cap {
                mem.truncate(2 * request as usize);
                mem.shrink_to_fit();
                if index == 1 {
                    self.payload.shrink_to_fit();
                }
            }
        }
    }
    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.meta[2] as usize
    }
    #[cfg(test)]
    pub(super) fn entry_count(&self) -> usize {
        self.meta[1] as usize
    }
}
impl std::ops::Index<&Key> for Slots {
    type Output = Slot;
    fn index(&self, key: &Key) -> &Slot {
        self.get(key).expect("an observed property")
    }
}
