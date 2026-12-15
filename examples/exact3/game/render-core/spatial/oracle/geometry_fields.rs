impl Planes {
    pub fn words(&self) -> Vec<u32> {
        self.0
            .iter()
            .flat_map(|p| {
                std::iter::once(u64::from(p.flushable))
                    .chain(p.inward.map(f64::to_bits))
                    .chain(p.operands.map(f64::to_bits))
            })
            .flat_map(|x| [x as u32, (x >> 32) as u32])
            .collect()
    }
}
