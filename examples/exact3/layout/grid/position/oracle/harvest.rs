pub(super) fn emit(op: i64, a: &[i64], b: &[i64]) {
    use std::fmt::Write;
    let mut line = format!("{}\t", op);
    for x in [op, a.len() as i64, b.len() as i64]
        .iter()
        .chain(a)
        .chain(b)
    {
        for byte in x.to_le_bytes() {
            write!(line, "{byte:02x}").unwrap();
        }
    }
    println!("gdrow {line}");
}
fn raw(v: U) -> i64 {
    v.raw().into()
}
fn opt(v: Option<U>) -> i64 {
    v.map(raw).unwrap_or(2147483648)
}
fn axis_words(x: Axis) -> [i64; 10] {
    [
        raw(x.bounds),
        raw(x.origin),
        opt(x.inset[0]),
        opt(x.inset[1]),
        opt(x.margin[0]),
        opt(x.margin[1]),
        raw(x.static_start),
        raw(x.static_size),
        x.align as i64,
        x.safe as i64,
    ]
}
impl Axis {
    fn offset(self, axis: usize, extent: U) -> U {
        let y = self.stock_offset(axis, extent);
        let mut a = axis_words(self).to_vec();
        a.extend([axis as i64, raw(extent)]);
        emit(1, &a, &[raw(self.room()), raw(y)]);
        y
    }
}
pub(crate) fn extra() {
    more();
    let u = U::from_raw;
    let mut seed = 941u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as i32
    };
    let aligns = [
        AlignSelf::Start,
        AlignSelf::End,
        AlignSelf::FlexEnd,
        AlignSelf::Center,
        AlignSelf::Stretch,
        AlignSelf::LastBaseline,
    ];
    for i in 0..256 {
        let mut unit = || u(if i < 160 { next() % 3000 } else { next() });
        let mut option = |bit: usize| {
            if (i >> bit) & 1 != 0 {
                Some(unit())
            } else {
                None
            }
        };
        let inset = [option(0), option(1)];
        let margin = [option(2), option(3)];
        let x = Axis {
            inset,
            margin,
            bounds: unit(),
            origin: unit(),
            static_start: unit(),
            static_size: unit(),
            align: aligns[(i >> 4) % aligns.len()],
            safe: i & 64 != 0,
        };
        x.offset(i % 2, unit());
        x.offset(1 - i % 2, unit());
    }
}
impl Positioned {
    fn state(&self) -> Vec<i64> {
        let b = self.containing.padding_box;
        let mut v = vec![
            self.writing.mode as i64,
            self.writing.direction as i64,
            raw(self.parent_size[0]),
            raw(self.parent_size[1]),
            raw(self.parent_offset.x),
            raw(self.parent_offset.y),
            raw(b.x),
            raw(b.y),
            raw(b.width),
            raw(b.height),
        ];
        for x in self.axes {
            v.extend(axis_words(x));
        }
        v
    }
    pub fn static_entry(&self) -> OutOfFlow {
        let e = self.stock_static_entry();
        let r = e.static_rect.unwrap();
        emit(
            3,
            &self.state(),
            &[
                raw(e.static_position.x),
                raw(e.static_position.y),
                raw(r.size.width),
                raw(r.size.height),
                r.align[0] as i64,
                r.align[1] as i64,
            ],
        );
        e
    }
    pub fn offset(&self, physical: LayoutSize) -> LayoutPoint {
        let mut a = self.state();
        a.extend([raw(physical.width), raw(physical.height)]);
        let o = self.stock_offset(physical);
        let inline = self.writing.mode.is_vertical() as usize;
        let mut b = [raw(o.x), raw(o.y), 0, 0];
        for i in 0..2 {
            if self.axes[i].inset == [None; 2] {
                b[i ^ inline] = 0;
                b[2 + (i ^ inline)] = 1;
            }
        }
        emit(4, &a, &b);
        o
    }
    pub fn needs_intrinsic(&self, style: &BoxStyle) -> bool {
        let mut a = self.state();
        a.extend([
            (style.size[0] == LengthValue::Auto) as i64,
            style.leaf_sizing.is_replaced() as i64,
            (self.writing.mode.is_vertical() != style.writing.mode.is_vertical()) as i64,
        ]);
        let yes = self.stock_needs_intrinsic(style);
        emit(5, &a, &[yes as i64]);
        yes
    }
    pub fn shrink(&mut self, sizes: MinMaxSizes) {
        let Available::Definite(a) = self.space.available[0] else {
            unreachable!()
        };
        self.stock_shrink(sizes);
        let Available::Definite(b) = self.space.available[0] else {
            unreachable!()
        };
        emit(
            6,
            &[raw(a), raw(sizes.min_content), raw(sizes.max_content)],
            &[raw(b)],
        );
    }
}
