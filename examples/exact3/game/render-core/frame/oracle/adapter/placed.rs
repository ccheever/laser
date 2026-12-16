    fn packed(self) -> k::RcPlaced {
        let [x, y, width, height] = self.rect.map(f32::to_bits);
        k::RcPlaced {
            x, y, width, height, depth: self.depth.to_bits(),
            layer: self.layer, tint: u32::from_le_bytes(self.tint),
        }
    }

    fn from_row(p: k::RcPlaced) -> Self {
        Self {
            rect: [p.x, p.y, p.width, p.height].map(f32::from_bits),
            depth: f32::from_bits(p.depth),
            layer: p.layer,
            tint: p.tint.to_le_bytes(),
        }
    }

    pub fn new(rect: [f32; 4], depth: f32) -> Self {
        let [l, t, r, b] = rect.map(f32::to_bits);
        Self::from_row(k::rc_placed_new(l, t, r, b, depth.to_bits()).unwrap())
    }

    pub fn layer(self, layer: i32) -> Self {
        let mut row = self.packed();
        assert!(k::rc_placed_layer(&mut row, layer).unwrap());
        Self::from_row(row)
    }

    pub fn tint(self, tint: [u8; 4]) -> Self {
        let mut row = self.packed();
        assert!(k::rc_placed_tint(&mut row, u32::from_le_bytes(tint)).unwrap());
        Self::from_row(row)
    }
