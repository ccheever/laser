fn encoded_direction(d: Direction) -> (u32, u32) {
    match d {
        Direction::Angle(a) => (0, a.to_bits()),
        Direction::Corner { right, bottom } => (1, right as u32 | ((bottom as u32) << 1)),
    }
}
fn packed_kind(kind: GradientKind) -> [u32; 8] {
    let mut v = [0; 8];
    let length = |x: Length, bit: u32, v: &mut [u32; 8]| match x {
        Length::Px(p) => p.to_bits(),
        Length::Percent(n) => {
            v[4] |= bit;
            n.to_bits()
        }
    };
    let at = match kind {
        GradientKind::Linear(d) => {
            (v[0], v[1]) = encoded_direction(d);
            return v;
        }
        GradientKind::Conic { from, at } => {
            v[0] = 2;
            v[1] = from.to_bits();
            at
        }
        GradientKind::Radial { circle, size, at } => {
            v[0] = 3;
            v[4] = (circle as u32) << 4;
            match size {
                RadialSize::Extent(e) => v[5] = e as u32,
                RadialSize::Radii([a, b]) => {
                    v[5] = 4;
                    v[6] = length(a, 4, &mut v);
                    v[7] = length(b, 8, &mut v)
                }
            }
            at
        }
    };
    v[2] = length(at[0], 1, &mut v);
    v[3] = length(at[1], 2, &mut v);
    v
}
fn packed_point(at: f32, tag: u32) -> u64 {
    u64::from(at.to_bits()) | (u64::from(tag) << 32)
}
fn positions(stops: &[Stop]) -> Vec<u64> {
    stops
        .iter()
        .map(|s| packed_point(s.at, s.unit as u32))
        .collect()
}
fn pixels(stops: &[(f32, Color)]) -> Vec<u64> {
    stops.iter().map(|&(p, c)| packed_point(p, c.0)).collect()
}
fn authored(c: ColorValue) -> [u32; 5] {
    use ColorValue::*;
    match c {
        Fixed(x) => [0, x.0, 0, 0, 0],
        LightDark(a, b) => [1, a.0, b.0, 0, 0],
        Role(x) => [2, x.into(), 0, 0, 0],
        Platform(x) => [3, x.into(), 0, 0, 0],
        Wide(x) => [4, x.into(), 0, 0, 0],
        Moving([a, b, c], alpha) => [
            5,
            a as u16 as u32,
            b as u16 as u32,
            c as u16 as u32,
            alpha.into(),
        ],
        Profiled(x) => [6, x.into(), 0, 0, 0],
    }
}
