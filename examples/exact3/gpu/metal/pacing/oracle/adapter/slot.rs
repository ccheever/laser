use gm_pacing_owner as owner;

impl Slot {
    fn row(&self) -> owner::GmPacingSlot {
        owner::GmPacingSlot {
            pending: self.pending.is_some().into(),
            awaiting_resize: self.awaiting_resize.into(),
            idle: self.idle,
            paused: self.paused.into(),
            delivered: self.delivered,
            fault: self.fault.is_some().into(),
            last_update_ns: self.last_update_ns,
            last_resumed_ns: self.last_resumed_ns,
            frame_thread: self.frame_thread.is_some().into(),
            begun: self.begun,
            generation: self.generation,
            stopping: self.stopping.into(),
            detached: match &self.detached {
                None => 0,
                Some(Ok(())) => 1,
                Some(Err(_)) => 2,
            },
            orphan: self.orphan.is_some().into(),
        }
    }

    fn apply(&mut self, row: owner::GmPacingSlot) {
        self.awaiting_resize = row.awaiting_resize != 0;
        self.idle = row.idle;
        self.paused = row.paused != 0;
        self.delivered = row.delivered;
        self.last_update_ns = row.last_update_ns;
        self.last_resumed_ns = row.last_resumed_ns;
        self.begun = row.begun;
        self.generation = row.generation;
        self.stopping = row.stopping != 0;
    }

    fn step(&mut self, op: u32, arg: u64, now: u64, flag: bool) -> u64 {
        let mut row = self.row();
        let action = owner::gm_link_slot(&mut row, op, arg, now, flag).unwrap();
        self.apply(row);
        action
    }
}

fn wait_slice(left: Duration) -> Duration {
    Duration::from_nanos(owner::gm_pacing_wait(left.as_nanos().try_into().unwrap_or(u64::MAX)).unwrap())
}
