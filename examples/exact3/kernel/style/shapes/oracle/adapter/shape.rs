use laser_style as k;
pub(crate) fn text(f: impl Fn(&mut [u8]) -> i64) -> String {
    let mut bytes = vec![0; 128];
    let mut n = f(&mut bytes);
    if n < -1 {
        let needed = u32::try_from(-2 - n).expect("CSS exceeds the K slice limit");
        bytes.resize(needed as usize, 0);
        n = f(&mut bytes);
    }
    bytes.truncate(n.try_into().unwrap());
    String::from_utf8(bytes).unwrap()
}
fn length(a: &[u64], index: u32) -> ShapeLength {
    let v = k::ks_shape_length_at(a, index).unwrap();
    let f = f32::from_bits(v.valueBits);
    match v.tag {
        0 => ShapeLength::Px(f),
        1 => ShapeLength::Percent(f),
        _ => unreachable!(),
    }
}
fn radius(a: &[u64], index: u32) -> ShapeRadius {
    let v = k::ks_shape_radius_at(a, index).unwrap();
    match v.tag {
        0 => ShapeRadius::Length(length(a, v.length)),
        1 => ShapeRadius::Closest,
        2 => ShapeRadius::Farthest,
        _ => unreachable!(),
    }
}

// The typed Rust view exists only for APIs lending &BasicShape.
pub(crate) fn project(a: &[u64]) -> BasicShape {
    let v = k::ks_shape_outside_shape(a).unwrap();
    let pos = || [length(a, v.x), length(a, v.y)];
    match v.tag {
        0 => BasicShape::None,
        1 => BasicShape::Circle {
            radius: radius(a, v.radius),
            position: pos(),
        },
        2 => BasicShape::Ellipse {
            radii: [radius(a, v.radius), radius(a, v.radiusY)],
            position: pos(),
        },
        3 => BasicShape::Inset {
            edges: std::array::from_fn(|i| length(a, v.first + u32::try_from(i).unwrap())),
            radius: length(a, v.radius),
        },
        4 => BasicShape::Polygon {
            points: (0..v.count)
                .map(|i| (length(a, v.first + 2*i), length(a, v.first + 2*i + 1)))
                .collect(),
            evenodd: v.evenodd != 0,
        },
        _ => unreachable!(),
    }
}

#[derive(Clone)]
pub struct ShapeOutside {
    words: Box<[u64]>,
    projection: std::sync::OnceLock<BasicShape>,
}
impl Default for ShapeOutside {
    fn default() -> Self {
        Self::parse("none").unwrap()
    }
}
impl PartialEq for ShapeOutside {
    fn eq(&self, b: &Self) -> bool {
        k::ks_shape_equal(&self.words, &b.words).unwrap()
    }
}
impl std::fmt::Debug for ShapeOutside {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ShapeOutside").field(self.shape()).finish()
    }
}
impl ShapeOutside {
    pub fn parse(s: &str) -> Option<Self> {
        u32::try_from(s.len()).ok()?;
        let mut a = [0; 130];
        let n = k::ks_shape_outside_parse(s.as_bytes(), &mut a).unwrap();
        (n != 0).then(|| Self {
            words: a[..n as usize].into(),
            projection: Default::default(),
        })
    }
    pub fn is_none(&self) -> bool {
        k::ks_shape_outside_is_none(&self.words).unwrap()
    }
    pub fn css(&self) -> String {
        text(|dst| k::ks_shape_outside_css(&self.words, dst).unwrap())
    }
    pub fn shape(&self) -> &BasicShape {
        self.projection.get_or_init(|| project(&self.words))
    }
}
