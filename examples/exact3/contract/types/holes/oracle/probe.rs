impl HoleWalker<'_, '_> {
    fn probe(&self, sp: Span) -> HoleInfo {
        self.holes.get(&sp).unwrap().clone()
    }
}
