fn costs() -> [u64; 3] {
    let mut charge = [0; 3];
    assert!(k::sw_block_costs(
        size_of::<(Place, Held)>() as u64,
        size_of::<(u64, Place)>() as u64,
        size_of::<usize>() as u64,
        size_of::<Checked>() as u64,
        cfg!(target_vendor = "apple"),
        &mut charge
    )
    .unwrap());
    charge
}
impl Blocks {
    fn event(&mut self, code: u32, charge: usize, checked: bool) {
        let mut meter = [self.charged as u64, self.layouts as u64, self.tick, 0, 0, 0];
        #[cfg(any(test, feature = "observe"))]
        {
            meter[3] = self.peak as u64;
            meter[4] = self.changes[0];
            meter[5] = self.changes[1];
        }
        assert!(k::sw_block_event(&mut meter, &costs(), code, charge as u64, checked).unwrap());
        self.charged = meter[0] as usize;
        self.layouts = meter[1] as usize;
        self.tick = meter[2];
        #[cfg(any(test, feature = "observe"))]
        {
            self.peak = meter[3] as usize;
            self.changes = [meter[4], meter[5]];
        }
    }
}
