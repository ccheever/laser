#[derive(Clone)]
struct Moves {
    page: [u64; 385],
    links: [u32; 131],
    len: usize,
    #[cfg(test)]
    visits: Arc<std::sync::atomic::AtomicUsize>,
}
impl Default for Moves {
    fn default() -> Self {
        Self {
            page: [0; 385],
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
    fn read(&self, index: usize) -> Option<PointerSample> {
        let mut row = [0; 6];
        ash::ash_move_read(&self.page, index as u32, &mut row).unwrap()
            .then(|| Contacts::decode(index % POINTER_IDS, row))
    }
    fn append(&mut self, id: usize, sample: PointerSample, slot: Slot) {
        let action = ash::ash_append(&mut self.links, id as u32, slot as u32).unwrap();
        assert!(ash::ash_move_store(&mut self.page, id as u32, action, &Contacts::encode(sample)).unwrap());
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
            Some(Input::Pointer(self.read(i).unwrap()))
        });
        #[cfg(test)]
        let records = count_visits(records, &self.visits);
        records
    }
}
