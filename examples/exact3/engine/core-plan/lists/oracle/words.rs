impl Margin {
    pub fn words(self) -> [u64; 4] {
        let [(a, x), (b, y)] = self.0.map(|side| match side {
            Length::Px(n) => (n.to_bits(), 0),
            Length::Percent(n) => (n.to_bits(), 1),
        });
        [a, b, x, y]
    }
}
