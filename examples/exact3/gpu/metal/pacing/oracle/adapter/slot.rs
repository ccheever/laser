impl Slot {
    fn record(&self) -> gm_visitors::GmPacingSlot {
        gm_visitors::GmPacingSlot {
            pending: self.pending.is_some().into(),
            awaiting_resize: self.awaiting_resize.into(),
            idle: self.idle,
            paused: self.paused.into(),
            delivered: self.delivered,
            last_update_ns: self.last_update_ns,
            generation: self.generation,
            begun: self.begun,
            stopping: self.stopping.into(),
            orphan: self.orphan.is_some().into(),
            ..Default::default()
        }
    }

    fn begin(&mut self) -> u64 {
        let mut record = self.record();
        let generation = gm_visitors::gm_link_begin(&mut record).unwrap();
        self.begun = record.begun;
        generation
    }

    fn offer(&mut self, generation: u64, now: u64, drops_paused: bool) -> u32 {
        let mut record = self.record();
        let action = gm_visitors::gm_link_deliver(&mut record, generation, now, 1, drops_paused).unwrap();
        self.awaiting_resize = record.awaiting_resize != 0;
        self.idle = record.idle;
        self.paused = record.paused != 0;
        self.delivered = record.delivered;
        self.last_update_ns = record.last_update_ns;
        action
    }

    fn step(&mut self, op: u32, arg: u64, now: u64, flag: bool) -> u32 {
        let mut words = [
            self.pending.as_ref().map_or(0, |p| p.update.serial),
            self.awaiting_resize as u64,
            self.idle.into(),
            self.paused as u64,
            self.delivered,
            self.last_update_ns,
            self.last_resumed_ns,
            self.generation,
            self.begun,
        ];
        let action =
            gm_pacing::gm_pacing_step(&mut words, op, arg, now, self.stopping, flag).unwrap();
        self.awaiting_resize = words[1] != 0;
        self.idle = words[2] as u32;
        self.paused = words[3] != 0;
        self.delivered = words[4];
        self.last_update_ns = words[5];
        self.last_resumed_ns = words[6];
        self.generation = words[7];
        self.begun = words[8];
        action
    }
}
