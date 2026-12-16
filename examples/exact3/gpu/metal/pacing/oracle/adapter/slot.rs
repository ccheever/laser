use gm_pacing_owner as owner;

// The generated K row persists for the run. Executor and surface code
// borrow its clocks and counters through the original field names.
impl std::ops::Deref for Slot {
    type Target = owner::GmPacingSlot;
    fn deref(&self) -> &Self::Target {
        &self.state
    }
}
impl std::ops::DerefMut for Slot {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}
impl Slot {
    fn row(&self) -> owner::GmPacingSlot {
        owner::GmPacingSlot {
            pending: self.pending.is_some().into(),
            awaiting_resize: self.awaiting_resize.into(),
            paused: self.paused.into(),
            fault: self.fault.is_some().into(),
            frame_thread: self.frame_thread.is_some().into(),
            stopping: self.stopping.into(),
            detached: match &self.detached {
                None => 0,
                Some(Ok(())) => 1,
                Some(Err(_)) => 2,
            },
            orphan: self.orphan.is_some().into(),
            ..self.state
        }
    }

    fn apply(&mut self, row: owner::GmPacingSlot) {
        self.awaiting_resize = row.awaiting_resize != 0;
        self.paused = row.paused != 0;
        self.stopping = row.stopping != 0;
        self.state = row;
    }

    fn step(&mut self, op: u32, arg: u64, now: u64, flag: bool) -> u64 {
        let mut row = self.row();
        let mut overflow = owner::GmPacingOverflow::default();
        let action = owner::gm_link_slot_profile(&mut row, op, arg, now, flag, &mut overflow).unwrap();
        if overflow.raised != 0 {
            self.apply(overflow.partial);
            // Use the crate's actual -C overflow-checks setting. It is
            // independent of debug_assertions and has no stable cfg.
            let _ = std::hint::black_box(u64::MAX) + 1;
        }
        self.apply(row);
        action
    }
}

fn wait_slice(left: Duration) -> Duration {
    Duration::from_nanos(
        owner::gm_pacing_wait(left.as_nanos().try_into().unwrap_or(u64::MAX)).unwrap(),
    )
}
