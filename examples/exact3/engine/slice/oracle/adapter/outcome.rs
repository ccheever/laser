impl Outcome {
    fn message(&self, index: u32) -> Option<String> {
        let mut pairs = vec![];
        for (a, b) in &self.failed {
            for s in [a, b] {
                pairs.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
                pairs.extend(s.as_bytes());
            }
        }
        let mut dst =
            vec![0; (self.name.len() + self.awaits.len() + self.fails.len() + pairs.len() + 128).min(u32::MAX as usize)];
        loop {
            let n = k::slice_message(
                self.holds,
                self.name.as_bytes(),
                self.awaits.as_bytes(),
                self.fails.as_bytes(),
                &pairs,
                index,
                &mut dst,
            )
            .unwrap();
            if n == -1 {
                assert!(dst.len() < u32::MAX as usize, "K output exceeds one loan");
                dst.resize((dst.len() * 2).min(u32::MAX as usize), 0);
                continue;
            }
            assert!(n >= 0);
            if n == 0 {
                return None;
            }
            dst.truncate(n as usize);
            return Some(String::from_utf8(dst).unwrap());
        }
    }
    pub fn wrong(&self) -> Option<String> {
        self.message(0)
    }
}
pub struct Report(pub Vec<Outcome>);
impl Report {
    pub fn failures(&self) -> Vec<String> {
        self.0
            .iter()
            .enumerate()
            .filter_map(|(i, o)| o.message(u32::try_from(i + 1).expect("outcome index exceeds u32")))
            .collect()
    }
}
