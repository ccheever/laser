fn region_words(r: Region) -> [u32; 7] {
    match r {
        Region::Cell(n) => [0, n.into(), 0, 0, 0, 0, 0],
        Region::Rect {
            x,
            y,
            width,
            height,
        } => [1, x, y, width, height, 0, 0],
        Region::Layer {
            filter,
            layer,
            rect: [x, y, w, h],
        } => [2, (filter == Filter::Linear) as u32, layer, x, y, w, h],
        Region::Picture {
            picture: Picture(p),
            frame,
        } => [3, p as u32, (p >> 32) as u32, frame, 0, 0, 0],
    }
}
fn order_words(order: Order) -> [u32; 2] {
    match order {
        Order::Y => [0, 0],
        Order::Key(k) => [1, k as u32],
    }
}
fn pair(v: Vec2) -> [u32; 2] {
    [v.x.to_bits(), v.y.to_bits()]
}
impl Sprite {
    fn decode(w: [u32; 18]) -> Self {
        let region = match w[0] {
            0 => Region::Cell(w[1] as u16),
            1 => Region::Rect {
                x: w[1],
                y: w[2],
                width: w[3],
                height: w[4],
            },
            2 => Region::Layer {
                filter: [Filter::Nearest, Filter::Linear][w[1] as usize],
                layer: w[2],
                rect: w[3..7].try_into().unwrap(),
            },
            3 => Region::Picture {
                picture: Picture(w[1] as u64 | ((w[2] as u64) << 32)),
                frame: w[3],
            },
            _ => unreachable!(),
        };
        let xy = |at: usize| Vec2::new(f32::from_bits(w[at]), f32::from_bits(w[at + 1]));
        Self {
            region,
            size: xy(7),
            tint: w[9].to_le_bytes(),
            layer: w[10] as i16,
            order: [Order::Y, Order::Key(w[12] as i32)][w[11] as usize],
            blend: [Blend::Opaque, Blend::Alpha, Blend::Add][w[13] as usize],
            pivot: xy(14),
            flip: [w[16] != 0, w[17] != 0],
        }
    }
    fn create(region: Region, size: Vec2) -> Self {
        let mut w = [0; 18];
        let [x, y] = pair(size);
        assert!(crate::g2::g2_sprite(&region_words(region), x, y, &mut w).unwrap());
        Self::decode(w)
    }
    pub fn cell(cell: u16, size: Vec2) -> Self {
        Self::create(Region::Cell(cell), size)
    }
    pub fn rect(x: u32, y: u32, width: u32, height: u32, size: Vec2) -> Self {
        Self::create(
            Region::Rect {
                x,
                y,
                width,
                height,
            },
            size,
        )
    }
    pub fn of(shown: impl Shown) -> Self {
        let (picture, frame) = shown.shown();
        Self::create(Region::Picture { picture, frame }, Vec2::ZERO)
    }
    pub fn in_layer(filter: Filter, layer: u32, rect: [u32; 4], size: Vec2) -> Self {
        Self::create(
            Region::Layer {
                filter,
                layer,
                rect,
            },
            size,
        )
    }
    fn change(self, field: u32, value: &[u32]) -> Self {
        let [a, b, c, d, e, f, g] = region_words(self.region);
        let [x, y] = pair(self.size);
        let [px, py] = pair(self.pivot);
        let [mode, key] = order_words(self.order);
        let mut w = [
            a,
            b,
            c,
            d,
            e,
            f,
            g,
            x,
            y,
            u32::from_le_bytes(self.tint),
            self.layer as u32,
            mode,
            key,
            self.blend as u32,
            px,
            py,
            self.flip[0] as u32,
            self.flip[1] as u32,
        ];
        assert!(crate::g2::g2_sprite_set(field, value, &mut w).unwrap());
        Self::decode(w)
    }
    pub fn region(self, v: Region) -> Self {
        self.change(0, &region_words(v))
    }
    pub fn size(self, v: Vec2) -> Self {
        self.change(1, &pair(v))
    }
    pub fn tint(self, v: [u8; 4]) -> Self {
        self.change(2, &[u32::from_le_bytes(v)])
    }
    pub fn layer(self, v: i16) -> Self {
        self.change(3, &[v as u32])
    }
    pub fn order(self, v: Order) -> Self {
        self.change(4, &order_words(v))
    }
    pub fn blend(self, v: Blend) -> Self {
        self.change(5, &[v as u32])
    }
    pub fn pivot(self, v: Vec2) -> Self {
        self.change(6, &pair(v))
    }
    pub fn flip(self, v: [bool; 2]) -> Self {
        self.change(7, &v.map(u32::from))
    }
    pub fn frame(self, v: u32) -> Self {
        self.change(8, &[v])
    }
}
