impl CoalescerState {
    fn query(&self, pending: bool) -> u32 {
        crate::tui_abi::ffi::tui_worker_query(
            !self.ticket_to_source.is_empty(),
            !self.dirty_sources.is_empty(),
            self.dirty_all,
            !self.trailing_sources.is_empty(),
            self.trailing_all,
            pending,
        )
        .unwrap()
    }
    fn step(&mut self, src: &str, op: u32, all: bool, valid: bool) -> u32 {
        let mut cell = [
            *self.in_flight_by_source.get(src).unwrap_or(&0) as u64,
            u64::from(self.dirty_sources.contains(src)),
            u64::from(self.trailing_sources.contains(src)),
        ];
        let effect = crate::tui_abi::ffi::tui_worker_step(&mut cell, op, all, valid).unwrap();
        assert_ne!(effect, u32::MAX);
        if cell[0] == 0 {
            self.in_flight_by_source.remove(src);
        } else {
            self.in_flight_by_source
                .insert(src.to_owned(), cell[0] as usize);
        }
        for (set, flag) in [
            (&mut self.dirty_sources, cell[1]),
            (&mut self.trailing_sources, cell[2]),
        ] {
            if flag == 0 {
                set.remove(src);
            } else {
                set.insert(src.to_owned());
            }
        }
        effect
    }
}
