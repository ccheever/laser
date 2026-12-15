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
