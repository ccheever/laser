impl Number {
    fn words(&self) -> [u32; 13] {
        let (mode, key) = match self.order {
            Order::Y => (0, 0),
            Order::Key(k) => (1, k as u32),
        };
        [
            self.value as u32,
            (self.value >> 32) as u32,
            self.size.to_bits(),
            u32::from_le_bytes(self.colour),
            self.digits.into(),
            self.zero_pad.into(),
            self.decimals.into(),
            self.percent.into(),
            self.minutes_seconds.into(),
            self.blend as u32,
            self.layer as u32,
            mode,
            key,
        ]
    }
    fn apply(mut w: [u32; 13], op: u32, value: &[u32]) -> Self {
        assert!(crate::g2::g2_number_edit(op, value, &mut w).unwrap());
        Self {
            value: i64::from(w[0]) | (i64::from(w[1]) << 32),
            size: f32::from_bits(w[2]),
            colour: w[3].to_le_bytes(),
            digits: u8::try_from(w[4]).expect("digit count exceeds u8"),
            zero_pad: w[5] != 0,
            decimals: u8::try_from(w[6]).expect("decimal count exceeds u8"),
            percent: w[7] != 0,
            minutes_seconds: w[8] != 0,
            blend: [Blend::Opaque, Blend::Alpha, Blend::Add][w[9] as usize],
            layer: w[10] as i16,
            order: [Order::Y, Order::Key(w[12] as i32)][w[11] as usize],
        }
    }
    pub fn new(value: i64, size: f32, colour: [u8; 4]) -> Self {
        Self::apply(
            [0; 13],
            0,
            &[
                value as u32,
                (value >> 32) as u32,
                size.to_bits(),
                u32::from_le_bytes(colour),
            ],
        )
    }
    pub fn value(self, v: i64) -> Self {
        Self::apply(self.words(), 1, &[v as u32, (v >> 32) as u32])
    }
    pub fn size(self, v: f32) -> Self {
        Self::apply(self.words(), 2, &[v.to_bits()])
    }
    pub fn colour(self, v: [u8; 4]) -> Self {
        Self::apply(self.words(), 3, &[u32::from_le_bytes(v)])
    }
    pub fn digits(self, v: u8) -> Self {
        Self::apply(self.words(), 4, &[v.into()])
    }
    pub fn zero_pad(self, v: bool) -> Self {
        Self::apply(self.words(), 5, &[v.into()])
    }
    pub fn decimals(self, v: u8) -> Self {
        Self::apply(self.words(), 6, &[v.into()])
    }
    pub fn percent(self, v: bool) -> Self {
        Self::apply(self.words(), 7, &[v.into()])
    }
    pub fn minutes_seconds(self, v: bool) -> Self {
        Self::apply(self.words(), 8, &[v.into()])
    }
    pub fn blend(self, v: Blend) -> Self {
        Self::apply(self.words(), 9, &[v as u32])
    }
    pub fn layer(self, v: i16) -> Self {
        Self::apply(self.words(), 10, &[v as u32])
    }
    pub fn order(self, v: Order) -> Self {
        Self::apply(
            self.words(),
            11,
            &match v {
                Order::Key(k) => [1, k as u32],
                Order::Y => [0, 0],
            },
        )
    }
}
