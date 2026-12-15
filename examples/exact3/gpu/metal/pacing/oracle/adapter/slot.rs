impl Slot {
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
