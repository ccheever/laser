impl BackgroundImage {
    pub fn check(css: &str) -> Result<Self, &'static str> {
        ks_check(css, false).map(Self)
    }
    pub fn check_mask(css: &str) -> Result<Self, &'static str> {
        ks_check(css, true).map(Self)
    }
}
impl Direction {
    pub fn axis(self) -> ([f32; 2], bool) {
        let (tag, value) = encoded_direction(self);
        let a = k::ks_grad_axis(tag != 0, value).unwrap();
        (
            [f32::from_bits(a as u32), f32::from_bits((a >> 32) as u32)],
            tag != 0,
        )
    }
}
fn geometric(g: &[u32]) -> Geometry {
    let a = (f32::from_bits(g[1]), f32::from_bits(g[2]));
    let b = (f32::from_bits(g[3]), f32::from_bits(g[4]));
    match g[0] {
        0 => Geometry::Linear { start: a, end: b },
        1 => Geometry::Conic {
            center: a,
            from: b.0,
        },
        2 => Geometry::Radial {
            center: a,
            radii: b,
        },
        _ => unreachable!(),
    }
}
impl Gradient {
    fn placement(&self, w: f32, h: f32) -> [u32; 6] {
        let mut g = [0; 6];
        assert!(
            k::ks_grad_geometry(&packed_kind(self.kind), w.to_bits(), h.to_bits(), &mut g).unwrap()
        );
        g
    }
    pub fn geometry(&self, width: f32, height: f32) -> Geometry {
        geometric(&self.placement(width, height))
    }
}
pub fn premultiplied_ramp(stops: &[(f32, Color)]) -> Vec<(f32, Color)> {
    let v = pixels(stops);
    let mut out = vec![0; k::ks_grad_premultiply(&v, &mut []).unwrap() as usize];
    assert_eq!(
        out.len(),
        k::ks_grad_premultiply(&v, &mut out).unwrap() as usize
    );
    out.into_iter()
        .map(|x| (f32::from_bits(x as u32), Color((x >> 32) as u32)))
        .collect()
}
