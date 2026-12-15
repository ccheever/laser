impl Text {
    pub fn new(string: &str, size: f32, colour: [u8; 4]) -> Self {
        let mut bytes = [0; TEXT_BYTES];
        match crate::g2::g2_inline(string.as_bytes(), &mut bytes).unwrap() {
            0 => (),
            280 => crate::refusal::text_length(string.len(), TEXT_BYTES),
            _ => unreachable!(),
        }
        Self::apply(
            bytes,
            u8::try_from(string.len()).expect("validated inline length"),
            [0; 9],
            0,
            &[size.to_bits(), u32::from_le_bytes(colour)],
        )
    }
    fn apply(bytes: [u8; TEXT_BYTES], len: u8, mut row: [u32; 9], op: u32, value: &[u32]) -> Self {
        assert!(crate::g2::g2_text_edit(op, value, &mut row).unwrap());
        Self {
            bytes,
            len,
            size: f32::from_bits(row[0]),
            colour: row[1].to_le_bytes(),
            layer: row[2] as i16,
            order: [Order::Y, Order::Key(row[4] as i32)][row[3] as usize],
            blend: [Blend::Opaque, Blend::Alpha, Blend::Add][row[5] as usize],
            alignment: [Alignment::Start, Alignment::Center, Alignment::End][row[6] as usize],
            line_gap: f32::from_bits(row[7]),
            set: GlyphSetId::new(row[8] as u16),
        }
    }
    fn edit(self, op: u32, value: &[u32]) -> Self {
        let (mode, key) = match self.order {
            Order::Y => (0, 0),
            Order::Key(k) => (1, k as u32),
        };
        Self::apply(
            self.bytes,
            self.len,
            [
                self.size.to_bits(),
                u32::from_le_bytes(self.colour),
                self.layer as u32,
                mode,
                key,
                self.blend as u32,
                self.alignment as u32,
                self.line_gap.to_bits(),
                self.set.get() as u32,
            ],
            op,
            value,
        )
    }
    pub fn string(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len as usize]).unwrap()
    }
    pub fn size(self, x: f32) -> Self {
        self.edit(1, &[x.to_bits()])
    }
    pub fn colour(self, x: [u8; 4]) -> Self {
        self.edit(2, &[u32::from_le_bytes(x)])
    }
    pub fn layer(self, x: i16) -> Self {
        self.edit(3, &[x as u32])
    }
    pub fn order(self, x: Order) -> Self {
        self.edit(
            4,
            &match x {
                Order::Y => [0, 0],
                Order::Key(k) => [1, k as u32],
            },
        )
    }
    pub fn blend(self, x: Blend) -> Self {
        self.edit(5, &[x as u32])
    }
    pub fn alignment(self, x: Alignment) -> Self {
        self.edit(6, &[x as u32])
    }
    pub fn line_gap(self, x: f32) -> Self {
        self.edit(7, &[x.to_bits()])
    }
    pub fn set(self, x: GlyphSetId) -> Self {
        self.edit(8, &[x.get().into()])
    }
}
