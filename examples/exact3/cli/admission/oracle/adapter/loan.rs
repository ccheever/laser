// v1 loan offsets. Rust strings supply UTF-8 and lists store offsets,
// including for zero-length values. Offset zero is never allocated.
struct Loan(Vec<u8>);
impl Loan {
    fn new() -> Self {
        Self(vec![0; 4])
    }
    fn next(&self) -> u32 {
        self.0.len().try_into().unwrap()
    }
    fn words(&mut self, words: &[u32]) -> u32 {
        let at = self.next();
        for w in words {
            self.0.extend(w.to_le_bytes());
        }
        at
    }
    fn string(&mut self, value: &str) -> u32 {
        let at = self.words(&[value.len().try_into().unwrap()]);
        self.0.extend(value.as_bytes());
        at
    }
    fn list(&mut self, offsets: &[u32]) -> u32 {
        let at = self.words(&[offsets.len().try_into().unwrap()]);
        self.words(offsets);
        at
    }
    fn text(&self, at: u64) -> String {
        Reader(&self.0[at as usize..]).text()
    }
}
