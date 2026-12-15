impl HoleWalker<'_, '_> {
    fn probe(&self, sp: Span) -> HoleInfo {
        self.holes
            .iter()
            .find(|pair| pair.0 == sp)
            .unwrap()
            .1
            .clone()
    }
}
