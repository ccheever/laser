impl OwnedAnimatedModel {
    pub fn read(bytes: Vec<u8>) -> Result<Self, Refused> {
        let pairs = super::ranges(&bytes)?;
        let span = |i: usize| (pairs[2 * i] as usize, pairs[2 * i + 1] as usize);
        Ok(Self {
            bytes,
            geometry: std::array::from_fn(span),
            sections: std::array::from_fn(|i| span(i + 6)),
        })
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn view(&self) -> AnimatedModel<'_> {
        self.borrow_with(|| {})
    }
    fn borrow_with(&self, mut visit: impl FnMut()) -> AnimatedModel<'_> {
        let mut lend = |(lo, hi)| {
            visit();
            &self.bytes[lo..hi]
        };
        AnimatedModel {
            geometry: ModelRecord {
                sections: self.geometry.map(&mut lend),
            },
            sections: self.sections.map(lend),
        }
    }
}
