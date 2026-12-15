impl Input {
    pub(crate) fn admit(
        &mut self,
        tick: Tick,
        fold: bool,
        queued: &mut Vec<QueuedArgs>,
    ) -> Option<QueuedArgs> {
        use std::{fs::OpenOptions, io::Write};
        let before = self.event_frame(false);
        let q = queued.len();
        let cleared = self.cleared();
        let result = self.admit_reference(tick, fold, queued);
        let after = self.event_frame(true);
        let mut line = Vec::new();
        for n in [
            tick.0,
            fold as u64,
            self.event_fault() as u64,
            q as u64,
            cleared,
            (q - queued.len()) as u64,
            before.len() as u64,
            after.len() as u64,
        ] {
            line.extend(n.to_le_bytes());
        }
        line.extend(before);
        line.extend(after);
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(std::env::var("EVENTS_LOG").unwrap())
            .unwrap();
        file.write_all(&line).unwrap();
        result
    }
}
