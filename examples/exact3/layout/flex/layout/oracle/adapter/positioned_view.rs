impl PositionedBox {
    pub fn fx_position_snapshot(&self) -> [u32; 24] {
        let mut q = [0; 24];
        for j in 0..4 {
            if let Some(v) = self.insets[j] {
                q[1 + j] = v.raw() as u32;
                q[5] |= 1 << j;
            }
        }
        let m = self.margin;
        q[6..10].copy_from_slice(&[m.top, m.right, m.bottom, m.left].map(|x| x.raw() as u32));
        for j in 0..2 {
            q[10 + j] = self.space.percent_basis[j].unwrap().raw() as u32;
            let Available::Definite(v) = self.space.available[j] else {
                unreachable!()
            };
            q[12 + j] = v.raw() as u32;
            if let Some((v, Definite(true))) = self.space.fixed[j] {
                q[14 + j] = v.raw() as u32;
                q[16] |= 1 << j;
            }
        }
        q[17] = self.inline as u32;
        q[18] = match self.stage {
            Stage::Start => 0,
            Stage::Shrink => 1,
            Stage::Place => 2,
        };
        q
    }
}
