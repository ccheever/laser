#[derive(Clone)]
struct Moves {
    slots: [[Option<PointerSample>; POINTER_IDS]; 2],
    links: [u32; 131],
    len: usize,
    #[cfg(test)]
    visits: Arc<std::sync::atomic::AtomicUsize>,
}
impl Default for Moves {
    fn default() -> Self {
        Self {
            slots: [[None; POINTER_IDS]; 2],
            links: [0; 131],
            len: 0,
            #[cfg(test)]
            visits: Arc::default(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    First,
    Keep,
    Replace,
    Merge,
}
fn slot(code: u32) -> Option<Slot> {
    [Slot::First, Slot::Keep, Slot::Replace, Slot::Merge]
        .get(code as usize)
        .copied()
}
impl Moves {
    fn append(&mut self, id: usize, sample: PointerSample, slot: Slot) {
        match ash::ash_append(&mut self.links, u32::try_from(id).unwrap(), slot as u32).unwrap() {
            1 => self.slots[1][id] = self.slots[0][id].take(),
            3 => self.slots[1][id] = None,
            _ => {}
        }
        self.slots[0][id] = Some(sample);
        self.len = self.links[1] as usize;
    }
    fn newest_first(&self) -> impl Iterator<Item = Input> + '_ {
        let mut link = 0;
        let records = std::iter::from_fn(move || {
            link = ash::ash_previous(&self.links, link).unwrap();
            if link == 0 {
                return None;
            }
            let i = link as usize - 1;
            Some(Input::Pointer(self.slots[i / 32][i % 32].unwrap()))
        });
        #[cfg(test)]
        let records = count_visits(records, &self.visits);
        records
    }
}
