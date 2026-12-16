impl Port {
    pub(super) fn declarations(&self, plan: &super::Plan) -> Result<(), String> {
        let mut msg = [0; 10];
        msg[0] = plan.actions.len() as u64;
        msg[1] = plan.writes.len() as u64;
        match self.call(173, &mut msg) {
            0 => (),
            6 => return Err("AllocationRefused".into()),
            _ => return Err("InvalidPlan".into()),
        }
        let mut words = plan.actions.iter().map(|action|
            u64::from(action.writes.start) | (u64::from(action.writes.len) << 32)
        ).chain(plan.writes.iter().map(|write| u64::from(write.slot.0)));
        let mut first = 0;
        let mut page = [0; 48];
        loop {
            let mut used = 0;
            for (dst, word) in page.iter_mut().zip(&mut words) {
                *dst = word;
                used += 1;
            }
            if used == 0 { return Ok(()); }
            msg[0] = first;
            match self.0.borrow_mut().send(0, 174, &[], &page[..used], &mut msg).unwrap() {
                0 => first += used as u64,
                6 => return Err("AllocationRefused".into()),
                _ => return Err("InvalidPlan".into()),
            }
        }
    }

    pub(super) fn access(&self, kind: u32, action: Option<super::ActionsId>, linked: bool,
                         book: bool, root: bool, local: bool, slot: u32) -> u32 {
        let mut msg = [0; 10];
        msg[0] = action.map_or(u64::MAX, |id| id.0.into());
        msg[1] = u64::from(kind);
        msg[2] = u64::from(linked) | (u64::from(book) << 1) |
            (u64::from(root) << 2) | (u64::from(local) << 3);
        msg[3] = slot.into();
        assert_eq!(self.call(175, &mut msg), 0);
        let code = msg[0] as u32;
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K access {kind} {code}");
        }
        code
    }

    pub(super) fn declaration_page(&self, id: super::ActionsId, dst: &mut [u64]) {
        let mut msg = [0; 10];
        let mut first = 0;
        while first < dst.len() {
            msg[0] = id.0.into();
            msg[1] = first as u64;
            assert_eq!(self.call(176, &mut msg), 0);
            let count = msg[0] as usize;
            assert!(count > 0);
            dst[first..first + count].copy_from_slice(&msg[1..=count]);
            first += count;
        }
    }
}
