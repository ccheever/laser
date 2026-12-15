// Scratch-only ABI access to the dependency's private remaining credits.
impl CumulativeBudget {
    pub fn sw_credits(&self) -> [usize; 5] {
        [
            self.limits.max_bytes - self.bytes_used,
            self.limits.max_text,
            self.limits.max_alloc_bytes - self.alloc_used,
            self.limits.max_items - self.items_used,
            self.max_strings_bytes - self.strings_used,
        ]
    }
    pub fn sw_commit(&mut self, r: [usize; 4]) {
        self.bytes_used = self.limits.max_bytes - r[0];
        self.alloc_used = self.limits.max_alloc_bytes - r[1];
        self.items_used = self.limits.max_items - r[2];
        self.strings_used = self.max_strings_bytes - r[3];
    }
}
