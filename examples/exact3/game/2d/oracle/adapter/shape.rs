impl Shape {
    fn words(&self) -> [u32; 13] {
        let [tag, a, b, c, d] = shape_kind(self.kind);
        let (present, width, colour) = self.outline.map_or((0, 0, 0), |o| {
            (1, o.width.to_bits(), u32::from_le_bytes(o.colour))
        });
        let (mode, key) = match self.order {
            Order::Key(k) => (1, k as u32),
            Order::Y => (0, 0),
        };
        [
            tag,
            a,
            b,
            c,
            d,
            u32::from_le_bytes(self.fill),
            present,
            width,
            colour,
            self.layer as u32,
            mode,
            key,
            self.blend as u32,
        ]
    }
    fn edited(mut row: [u32; 13], op: u32, value: &[u32]) -> Self {
        assert!(crate::g2::g2_shape_edit(op, value, &mut row).unwrap());
        let [a, b, c, d] = [row[1], row[2], row[3], row[4]].map(f32::from_bits);
        let kind = match row[0] {
            2 => ShapeKind::Circle { radius: a },
            3 => ShapeKind::Ring {
                radius: a,
                width: b,
            },
            4 => ShapeKind::Arc {
                radius: a,
                width: b,
                from: c,
                to: d,
            },
            5 => ShapeKind::Box {
                half: Vec2::new(a, b),
                corner: c,
            },
            6 => ShapeKind::Line {
                to: Vec2::new(a, b),
                width: c,
            },
            7 => ShapeKind::Capsule {
                to: Vec2::new(a, b),
                radius: c,
            },
            _ => unreachable!(),
        };
        Self {
            kind,
            fill: row[5].to_le_bytes(),
            outline: (row[6] != 0).then_some(Outline {
                width: f32::from_bits(row[7]),
                colour: row[8].to_le_bytes(),
            }),
            layer: row[9] as i16,
            order: [Order::Y, Order::Key(row[11] as i32)][row[10] as usize],
            blend: [Blend::Opaque, Blend::Alpha, Blend::Add][row[12] as usize],
        }
    }
    pub fn new(kind: ShapeKind, fill: [u8; 4]) -> Self {
        let [tag, a, b, c, d] = shape_kind(kind);
        Self::edited([0; 13], 0, &[tag, a, b, c, d, u32::from_le_bytes(fill)])
    }
    pub fn kind(self, v: ShapeKind) -> Self {
        Self::edited(self.words(), 1, &shape_kind(v))
    }
    pub fn fill(self, v: [u8; 4]) -> Self {
        Self::edited(self.words(), 2, &[u32::from_le_bytes(v)])
    }
    pub fn outline(self, width: f32, colour: [u8; 4]) -> Self {
        Self::edited(
            self.words(),
            3,
            &[1, width.to_bits(), u32::from_le_bytes(colour)],
        )
    }
    pub fn layer(self, v: i16) -> Self {
        Self::edited(self.words(), 4, &[v as u32])
    }
    pub fn order(self, v: Order) -> Self {
        Self::edited(
            self.words(),
            5,
            &match v {
                Order::Key(k) => [1, k as u32],
                Order::Y => [0, 0],
            },
        )
    }
    pub fn blend(self, v: Blend) -> Self {
        Self::edited(self.words(), 6, &[v as u32])
    }
}
