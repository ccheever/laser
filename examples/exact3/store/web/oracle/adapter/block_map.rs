use crate::k;

#[derive(Default)]
struct Pins {
    state: [u32; 4],
    nodes: Vec<[u64; 5]>,
    buckets: Vec<u32>,
    loans: Vec<Option<Held>>,
}
impl Pins {
    fn number(&self, &(file, offset): &Place) -> u32 {
        k::sw_block_find(self.nodes.as_flattened(), &self.buckets, file, offset).unwrap()
    }
    fn get(&self, place: &Place) -> Option<&Held> {
        let index = self.number(place).checked_sub(1)? as usize;
        self.loans[index].as_ref()
    }
    fn get_mut(&mut self, place: &Place) -> Option<&mut Held> {
        let index = self.number(place).checked_sub(1)? as usize;
        self.loans[index].as_mut()
    }
    fn values(&self) -> impl Iterator<Item = &Held> {
        self.loans.iter().flatten()
    }
    fn values_mut(&mut self) -> impl Iterator<Item = &mut Held> {
        self.loans.iter_mut().flatten()
    }
    fn put(&mut self, (file, at): Place, pin: Held) {
        let size = k::sw_block_capacity(&self.state, self.buckets.len() as u32).unwrap() as usize;
        if size != self.buckets.len() {
            self.nodes.resize(size, [0; 5]);
            self.buckets.resize(size, 0);
            self.loans.resize_with(size, || None);
            assert!(k::sw_blocks_grow(
                &self.state,
                self.nodes.as_flattened_mut(),
                &mut self.buckets
            )
            .unwrap());
        }
        let link = k::sw_block_insert(
            &mut self.state,
            self.nodes.as_flattened_mut(),
            &mut self.buckets,
            file,
            at,
        )
        .unwrap();
        assert_ne!(link, 0);
        self.loans[link as usize - 1] = Some(pin);
    }
    fn bump(&mut self, link: u32) -> &mut Held {
        assert!(
            k::sw_block_touch(&mut self.state, self.nodes.as_flattened_mut(), link, false).unwrap()
        );
        self.loans[link as usize - 1].as_mut().unwrap()
    }
    fn take(&mut self, link: u32) -> Held {
        assert!(k::sw_block_drop(
            &mut self.state,
            self.nodes.as_flattened_mut(),
            &mut self.buckets,
            link
        )
        .unwrap());
        self.loans[link as usize - 1].take().unwrap()
    }
}
impl std::ops::Index<&Place> for Pins {
    type Output = Held;
    fn index(&self, place: &Place) -> &Held {
        self.get(place).unwrap()
    }
}

fn chunk(length: usize) -> usize {
    k::sw_chunk_bytes(length as u64, cfg!(target_vendor = "apple")).unwrap() as usize
}
