impl Port {
    pub(super) fn pane_count(&self) -> u64 {
        let mut msg = [0; 10];
        assert_eq!(self.call(198, &mut msg), 0);
        msg[0]
    }

    pub(super) fn pane_bounds(&self, group: u32) -> Option<(i32, i32)> {
        let mut msg = [0; 10];
        msg[0] = u64::from(group);
        assert_eq!(self.call(198, &mut msg), 0);
        (msg[1] != 0).then_some(((msg[1] >> 32) as i32, msg[1] as i32))
    }

    pub(super) fn pane_begin(&self) -> Result<(), exact_core::CoreFault> {
        match self.call(200, &mut [0; 10]) {
            0 => Ok(()),
            6 => Err(exact_core::CoreFault::AllocationRefused),
            code => panic!("modal snapshot {code}"),
        }
    }

    pub(super) fn pane_retain(&self, groups: &[u64]) {
        let status = self.0.borrow_mut().send(0, 201, &[], groups, &mut [0; 10]).unwrap();
        assert_eq!(status, 0);
    }

    pub(super) fn pane_finish(&self, accepted: bool) {
        let mut msg = [0; 10];
        msg[0] = accepted.into();
        assert_eq!(self.call(202, &mut msg), 0);
    }
}
