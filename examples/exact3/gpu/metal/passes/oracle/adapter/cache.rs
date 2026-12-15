struct Cache([u64; 38]);
impl Cache {
    fn new() -> Self {
        let mut words = [0; 38];
        words[3] = 1;
        Self(words)
    }
    fn visit(
        &mut self,
        event: u32,
        slot: u32,
        id: u32,
        same: bool,
        offset: u64,
        size: u64,
    ) -> bool {
        gm_passes::gm_passes_event(&mut self.0, event, slot, id, same, offset, size).unwrap()
    }
    fn mask(&mut self, event: u32, slot: u32) -> bool {
        self.visit(event, slot, 0, false, 0, 0)
    }
}
