use port_canvas::ffi;
impl Default for Matrix {
    fn default() -> Self {
        let mut dst = [0.; 6];
        assert_eq!(ffi::canvas_matrix(0, &[], &[], &mut dst).unwrap(), 6);
        Self::unpack(dst)
    }
}
impl Matrix {
    /// From six numbers.
    pub fn new(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> Matrix {
        Self::unpack(Self { a, b, c, d, e, f }.operands())
    }
    /// The six list operands.
    pub fn operands(self) -> [f64; 6] {
        self.call(6, &[]).unwrap()
    }
    fn call(self, code: u32, b: &[f64]) -> Option<[f64; 6]> {
        let mut dst = [0.; 6];
        let n = ffi::canvas_matrix(code, &[self.a, self.b, self.c, self.d, self.e, self.f], b, &mut dst).unwrap();
        (n != 0).then_some(dst)
    }
    fn unpack([a, b, c, d, e, f]: [f64; 6]) -> Self {
        Self { a, b, c, d, e, f }
    }
    /// Concatenate matrices.
    pub fn then(self, m: Matrix) -> Self {
        Self::unpack(self.call(1, &m.operands()).unwrap())
    }
    /// Map one point.
    pub fn apply(self, x: f64, y: f64) -> (f64, f64) {
        let v = self.call(2, &[x, y]).unwrap();
        (v[0], v[1])
    }
    /// Determinant.
    pub fn det(self) -> f64 {
        self.call(3, &[]).unwrap()[0]
    }
    /// Check for an inverse.
    pub fn invertible(self) -> bool {
        self.call(4, &[]).is_some()
    }
    /// Inverse matrix.
    pub fn invert(self) -> Option<Matrix> {
        self.call(5, &[]).map(Self::unpack)
    }
}
fn curve(op: u32, args: &[f64]) -> Option<((f64, f64), Vec<Seg>)> {
    let mut dst = [0.; 58];
    let n = ffi::canvas_curve(op, args, &mut dst).unwrap() as usize;
    if n == 0 {
        return None;
    }
    let segs = dst[2..n]
        .chunks_exact(7)
        .map(|v| match v[0] {
            1. => Seg::Line(v[5], v[6]),
            2. => Seg::Cubic(v[1], v[2], v[3], v[4], v[5], v[6]),
            _ => unreachable!(),
        })
        .collect();
    Some(((dst[0], dst[1]), segs))
}
/// Normalize arc angles.
pub fn angles(start: f64, end: f64, anticlockwise: bool) -> (f64, f64) {
    let mut v = [0.; 2];
    assert!(ffi::canvas_angles(start, end, anticlockwise, &mut v).unwrap());
    (v[0], v[1])
}
/// Expand an ellipse.
pub fn ellipse(
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
    rotation: f64,
    start: f64,
    end: f64,
    anticlockwise: bool,
) -> ((f64, f64), Vec<Seg>) {
    curve(
        0,
        &[
            cx,
            cy,
            rx,
            ry,
            rotation,
            start,
            end,
            anticlockwise as u8 as f64,
        ],
    )
    .unwrap()
}
/// Tangent arc.
pub fn arc_to(
    p0: (f64, f64),
    p1: (f64, f64),
    p2: (f64, f64),
    r: f64,
) -> Option<((f64, f64), Vec<Seg>)> {
    curve(1, &[p0.0, p0.1, p1.0, p1.1, p2.0, p2.1, r])
}
/// Rounded rectangle.
pub fn round_rect(x: f64, y: f64, w: f64, h: f64, radii: &[Radius]) -> ((f64, f64), Vec<Seg>) {
    let mut a = vec![x, y, w, h];
    for r in radii {
        a.extend([r.x, r.y])
    }
    curve(2, &a).unwrap()
}
