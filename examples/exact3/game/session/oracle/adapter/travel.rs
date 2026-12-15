#[derive(Default, Clone)]
pub(super) struct Sum {
    terms: Vec<f64>,
}
impl Sum {
    fn values(&self) -> &[f64] {
        if self.terms.is_empty() {
            &[0.0]
        } else {
            &self.terms
        }
    }
    fn spare(&mut self, n: usize) -> u32 {
        let start = self.values().len();
        self.terms.resize(start + n, 0.);
        start.try_into().unwrap()
    }
    pub(super) fn add(&mut self, value: f64) {
        let n = self.spare(1);
        let len = crate::ffi::gs_sum_add(&mut self.terms, n, value).unwrap();
        assert!(len > 0);
        self.terms.truncate(len as usize);
    }
    fn parts(&self) -> impl Iterator<Item = f64> + '_ {
        self.values().iter().copied()
    }
    fn clear(&mut self) {
        self.terms.clear();
    }
    fn leading(&self) -> (f64, f64) {
        let part = |low| crate::ffi::gs_sum_part(self.values(), low).unwrap();
        (part(false), part(true))
    }
    fn grid(&self) -> i32 {
        crate::ffi::gs_grid(self.values()).unwrap()
    }
    fn product(&mut self, x: f64, y: f64) {
        let n = self.spare(2);
        let len = crate::ffi::gs_product(&mut self.terms, n, x, y).unwrap();
        assert!(len > 0);
        self.terms.truncate(len as usize);
    }
    fn step(&mut self, distance: f64) -> i32 {
        let mut rest = vec![0.; self.values().len() + 3];
        let n = crate::ffi::gs_step(self.values(), distance, &mut rest).unwrap();
        if n != 0 {
            assert!(n.unsigned_abs() <= rest.len() as u64);
            rest.truncate(n.unsigned_abs() as usize);
            self.terms = rest;
        }
        n.signum() as i32
    }
}
