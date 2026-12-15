impl Appends {
    fn words(&self) -> [u64; 9] {
        let [a, b] = self.spares.map(|s| s.map_or(0, |n| u64::from(n) + 1));
        [
            self.file.into(),
            self.end,
            a,
            b,
            self.seal,
            self.overrun,
            self.written[0],
            self.written[1],
            self.written[2],
        ]
    }
    fn restore(&mut self, state: [u64; 9]) {
        self.file = state[0] as u32;
        self.end = state[1];
        self.spares = [state[2], state[3]].map(|n| n.checked_sub(1).map(|id| id as u32));
        self.overrun = state[5];
        self.written = [state[6], state[7], state[8]];
    }
}
