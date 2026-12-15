use crate::k;
pub type Affine = [f32; 6];
pub use crate::constants::IDENTITY;
pub(crate) fn encode([a, b, c, d, e, f]: Affine) -> k::SvgAffine {
    k::SvgAffine {
        a,
        b,
        c,
        d,
        e,
        f,
        ok: true,
    }
}
pub(crate) fn decode(m: k::SvgAffine) -> Affine {
    [m.a, m.b, m.c, m.d, m.e, m.f]
}
pub fn apply(m: Affine, (x, y): (f32, f32)) -> (f32, f32) {
    let p = k::svg_apply(&encode(m), x, y).unwrap();
    (p.x, p.y)
}
pub fn invert(m: Affine) -> Option<Affine> {
    let m = k::svg_invert(&encode(m)).unwrap();
    m.ok.then(|| decode(m))
}
pub fn mul(a: Affine, b: Affine) -> Affine {
    decode(k::svg_mul(&encode(a), &encode(b)).unwrap())
}
pub fn is_identity(m: Affine) -> bool {
    k::svg_is_identity(&encode(m)).unwrap()
}
pub fn scale(x: f32, y: f32) -> Affine {
    decode(k::svg_scale(x, y).unwrap())
}
pub fn translate(x: f32, y: f32) -> Affine {
    decode(k::svg_translate(x, y).unwrap())
}
pub fn rotate(x: f32) -> Affine {
    decode(k::svg_rotate(x).unwrap())
}
pub fn parse_length(s: &str) -> Option<f32> {
    let v = k::svg_parse_length(s.as_bytes()).unwrap();
    v.ok.then_some(v.value)
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TransformFn {
    Matrix(Affine),
    Translate(f32, f32),
    Scale(f32, f32),
    Rotate(f32, f32, f32),
    Skew(f32, f32),
}
impl TransformFn {
    fn unpack(row: &[u32]) -> Self {
        let [a, b, c, d, e, f] = <[u32; 6]>::try_from(&row[1..]).unwrap().map(f32::from_bits);
        match row[0] {
            1 => Self::Matrix([a, b, c, d, e, f]),
            2 => Self::Translate(a, b),
            3 => Self::Scale(a, b),
            4 => Self::Rotate(a, b, c),
            5 => Self::Skew(a, b),
            _ => unreachable!(),
        }
    }
    fn pack(&self) -> k::SvgTransform {
        let (kind, [x, y, z, d, e, f]) = match *self {
            Self::Matrix(a) => (1, a),
            Self::Translate(a, b) => (2, [a, b, 0., 0., 0., 0.]),
            Self::Scale(a, b) => (3, [a, b, 0., 0., 0., 0.]),
            Self::Rotate(a, b, c) => (4, [a, b, c, 0., 0., 0.]),
            Self::Skew(a, b) => (5, [a, b, 0., 0., 0., 0.]),
        };
        k::SvgTransform {
            kind,
            x,
            y,
            z,
            d,
            e,
            f,
        }
    }
    pub fn matrix(&self) -> Affine {
        decode(k::svg_function_matrix(&self.pack()).unwrap())
    }
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TransformList(pub Vec<TransformFn>);
impl TransformList {
    pub const MAX: usize = crate::constants::MAX;
    pub fn parse(s: &str) -> Option<Self> {
        let mut buf = [0; Self::MAX * 7];
        let n = k::svg_parse_transforms(s.as_bytes(), &mut buf).unwrap();
        if n == u32::MAX {
            return None;
        }
        Some(Self(
            buf[..n as usize * 7]
                .chunks_exact(7)
                .map(TransformFn::unpack)
                .collect(),
        ))
    }
    fn rows(&self) -> Vec<u32> {
        self.0
            .iter()
            .flat_map(|t| {
                let k::SvgTransform {
                    kind,
                    x,
                    y,
                    z,
                    d,
                    e,
                    f,
                } = t.pack();
                [
                    kind,
                    x.to_bits(),
                    y.to_bits(),
                    z.to_bits(),
                    d.to_bits(),
                    e.to_bits(),
                    f.to_bits(),
                ]
            })
            .collect()
    }
    pub fn matrix(&self) -> Affine {
        decode(k::svg_matrix(&self.rows(), self.0.len() as u32).unwrap())
    }
    pub fn is_finite(&self) -> bool {
        k::svg_is_finite(&self.rows(), self.0.len() as u32).unwrap()
    }
    pub fn css(&self) -> String {
        let mut buf = vec![0; self.0.len() * 512 + 4];
        let n = k::svg_css(&self.rows(), self.0.len() as u32, &mut buf).unwrap();
        assert_ne!(n, u32::MAX);
        buf.truncate(n as usize);
        String::from_utf8(buf).unwrap()
    }
}
