impl Asm {
    /// Append a branch-free K fragment to this open writer.
    pub fn expressions_append(&mut self, bytes: &[u8]) { self.w.bytes(bytes); }

    /// Lend the unfinished writer, placed targets and pending operands.
    pub fn expressions_parts(self) -> (Vec<u8>, Vec<u64>, Vec<u64>) {
        let mut bytes = self.w.into_vec();
        bytes.push(0);
        let labels = self.labels.into_iter().map(|p| p.map_or(0, |v| u64::from(v)+1)).collect();
        let patches = self.patches.into_iter().map(|(at, label)| {
            (u64::from(u32::try_from(at).unwrap()) << 32) | u64::from(u32::try_from(label.0).unwrap())
        }).collect();
        (bytes, labels, patches)
    }
}
