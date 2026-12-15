impl Cell {
    pub fn words(self) -> [u32; 11] {
        let Self {
            limits: Box3 { lo, hi },
            scale: s,
            axis,
            fixed,
        } = self;
        [
            lo.x.to_bits(),
            lo.y.to_bits(),
            lo.z.to_bits(),
            hi.x.to_bits(),
            hi.y.to_bits(),
            hi.z.to_bits(),
            s.x.to_bits(),
            s.y.to_bits(),
            s.z.to_bits(),
            axis.map_or(0, |x| x as u32 + 1),
            fixed as u32,
        ]
    }
}
