// Wrap the original method only in the observer tree. No assertions or
// computations from this observer are used by the adapter.
impl Sim {
    pub fn input(&mut self, event: InputEvent) -> Result<(), Refused> {
        use std::io::Write;
        let mut w = Writer::new();
        w.u64(self.world.tick);
        w.bool(self.trace.borrow().active);
        w.bool(self.trace.borrow().capsule);
        w.u32(self.input.fault.map_or(0, |f| f as u32 + 1));
        #[cfg(test)]
        w.u8(self.trace_fault);
        #[cfg(not(test))]
        w.u8(0);
        w.u64(self.trace.borrow().serial as u64);
        w.bool(self.args_paused);
        w.bool(self.folded);
        w.bytes(&data::encode(&event));
        w.bytes(&data::encode(&self.input.pending.presses));
        w.bytes(&data::encode(&self.input.pending.queue));
        w.bytes(&data::encode(&self.input.moves));
        w.bytes(&self.observe_log());
        let result = self.reference_input(event);
        let status = match &result {
            Ok(()) => 0,
            Err(Refused::InputBeforeNow { .. }) => 1,
            Err(Refused::PressLimit { .. }) => 2,
            Err(Refused::Arguments(_)) => 3,
            Err(Refused::Content(e)) => e.data.code[1..].parse().unwrap(),
            _ => unreachable!(),
        };
        w.u32(status);
        w.bool(self.paused);
        w.bool(self.folded);
        w.bytes(&data::encode(&self.input.pending.queue));
        w.bytes(&data::encode(&self.input.moves));
        w.bytes(&self.observe_log());
        w.len(self.queued.len());
        for (tick, _, pause) in &self.queued {
            w.u64(tick.0);
            w.bool(*pause);
        }
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(std::env::var("QUEUE_LOG").unwrap())
            .unwrap();
        let line: String = w.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
        writeln!(file, "{} {}", std::thread::current().name().unwrap(), line).unwrap();
        result
    }
    fn observe_log(&self) -> Vec<u8> {
        let mut w = Writer::new();
        for (cursor, tick, event) in &*self.trace.borrow().log {
            w.u64(*cursor as u64);
            w.u64(tick.0);
            w.bytes(&data::encode(event));
        }
        w.into_bytes()
    }
}
