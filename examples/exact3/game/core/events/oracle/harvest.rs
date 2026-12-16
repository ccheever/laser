// The frame's two anchor lists as the unmodified crate's Data encodes them;
// the adapter's frame.rs calls the same method and K writes them there.
impl Anchors {
    fn lists(&self, _mode: u32, w: &mut Writer) {
        self.primary.encode(w);
        #[cfg(exact_game_two_contacts)]
        self.slots.encode(w);
        #[cfg(not(exact_game_two_contacts))]
        w.len(0);
    }
}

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
