use crate::geom::Matrix;
use port_canvas::ffi;

#[derive(Debug, Default, PartialEq, Clone, Copy)]
pub(crate) struct Outline(pub(crate) [u32; 12]);
#[allow(non_upper_case_globals)]
impl Outline {
    pub const Empty: Self = Self([0; 12]);
    pub const Other: Self = Self([6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    fn update(&mut self, op: u32, v: &[f64]) {
        assert!(ffi::canvas_outline(&mut self.0, op, v).unwrap());
    }
    pub fn move_to(&mut self, x: f64, y: f64) {
        self.update(0, &[x, y])
    }
    pub fn line_to(&mut self, x: f64, y: f64) {
        self.update(1, &[x, y])
    }
    pub fn close(&mut self) {
        self.update(2, &[])
    }
    pub fn other(&mut self) {
        self.update(3, &[])
    }
    pub fn rect(mut self, x: f64, y: f64, w: f64, h: f64) -> Self {
        self.update(4, &[x, y, w, h]);
        self
    }
    pub fn through(&mut self, m: Matrix) {
        self.update(5, &m.operands())
    }
    pub fn rectangle(&self) -> bool {
        ffi::canvas_rectangle(&self.0).unwrap()
    }
}
fn convert(m: Matrix, clamp: bool) -> Option<Matrix> {
    let mut dst = [0.; 6];
    let ok = ffi::canvas_opposite(&m.operands(), clamp, &mut dst).unwrap();
    let [a, b, c, d, e, f] = dst;
    ok.then_some(Matrix { a, b, c, d, e, f })
}
pub(crate) fn inverse(m: Matrix) -> Option<Matrix> {
    convert(m, false)
}
pub(crate) fn clamped(m: Matrix) -> Matrix {
    convert(m, true).unwrap()
}
