use laser_style as k;
pub(crate) fn text(f: impl Fn(&mut [u8]) -> i64) -> String {
    let mut bytes = vec![0; 128];
    let mut n = f(&mut bytes);
    if n < -1 {
        bytes.resize((-2 - n) as usize, 0);
        n = f(&mut bytes);
    }
    bytes.truncate(n.try_into().unwrap());
    String::from_utf8(bytes).unwrap()
}
fn length(v: u64) -> ShapeLength {
    let f = f32::from_bits(v as u32);
    match v >> 32 {
        0 => ShapeLength::Px(f),
        1 => ShapeLength::Percent(f),
        _ => unreachable!(),
    }
}
fn radius(v: u64) -> ShapeRadius {
    match v >> 32 {
        2 => ShapeRadius::Closest,
        3 => ShapeRadius::Farthest,
        _ => ShapeRadius::Length(length(v)),
    }
}
fn pack(v: ShapeLength) -> u64 {
    match v {
        ShapeLength::Px(n) => n.to_bits() as u64,
        ShapeLength::Percent(n) => (1 << 32) | n.to_bits() as u64,
    }
}
fn rad(v: ShapeRadius) -> u64 {
    match v {
        ShapeRadius::Closest => 2 << 32,
        ShapeRadius::Farthest => 3 << 32,
        ShapeRadius::Length(l) => pack(l),
    }
}
impl CssShape {
    pub(crate) fn unpack(a: &[u64]) -> Self {
        let pos = || [length(a[4]), length(a[5])];
        let geometry = match a[0] {
            0 => BasicShape::None,
            1 => BasicShape::Circle {
                radius: radius(a[2]),
                position: pos(),
            },
            2 => BasicShape::Ellipse {
                radii: [radius(a[2]), radius(a[3])],
                position: pos(),
            },
            3 => BasicShape::Inset {
                edges: std::array::from_fn(|i| length(a[2 + i])),
                radius: length(a[6]),
            },
            4 => BasicShape::Polygon {
                points: a[2..]
                    .chunks_exact(2)
                    .map(|v| (length(v[0]), length(v[1])))
                    .collect(),
                evenodd: a[1] != 0,
            },
            _ => unreachable!(),
        };
        Self {
            geometry,
            position_written: a[0] != 4 && a[1] != 0,
        }
    }
    pub(crate) fn words(&self) -> Vec<u64> {
        self.geometry.words(self.position_written)
    }
    pub(crate) fn parse(input: &str) -> Option<Self> {
        let mut a = [0; 130];
        let n = k::ks_css_shape_parse(input.as_bytes(), &mut a).unwrap();
        (n != 0).then(|| Self::unpack(&a[..n as usize]))
    }
}
impl BasicShape {
    fn words(&self, written: bool) -> Vec<u64> {
        let flag = written as u64;
        match self {
            Self::None => vec![0, 0],
            Self::Circle {
                radius,
                position: [x, y],
            } => vec![1, flag, rad(*radius), 0, pack(*x), pack(*y)],
            Self::Ellipse {
                radii: [a, b],
                position: [x, y],
            } => vec![2, flag, rad(*a), rad(*b), pack(*x), pack(*y)],
            Self::Inset {
                edges: [t, r, b, l],
                radius,
            } => vec![3, 0, pack(*t), pack(*r), pack(*b), pack(*l), pack(*radius)],
            Self::Polygon { points, evenodd } => {
                let mut a = vec![4, *evenodd as u64];
                for (x, y) in points.iter() {
                    a.extend([pack(*x), pack(*y)])
                }
                a
            }
        }
    }
    fn css(&self, outside: bool) -> String {
        let a = self.words(false);
        text(|v| k::ks_css_shape_css(&a, outside, v).unwrap())
    }
}
