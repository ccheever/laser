use crate::dt_ffi;
#[derive(Debug, Clone)]
pub struct Rng(pub(crate) u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(dt_ffi::dt_rng_new(seed).unwrap())
    }
    pub fn next_u64(&mut self) -> u64 {
        dt_ffi::dt_rng_next_u64(&mut self.0).unwrap()
    }
    pub fn below(&mut self, n: u64) -> u64 {
        dt_ffi::dt_rng_below(&mut self.0, n).unwrap()
    }
    pub fn chance(&mut self, num: u64, den: u64) -> bool {
        dt_ffi::dt_rng_chance(&mut self.0, num, den).unwrap()
    }
    pub fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[dt_ffi::dt_rng_pick(&mut self.0, xs.len().try_into().unwrap()).unwrap() as usize]
    }
    pub fn range(&mut self, lo: usize, hi: usize) -> usize {
        dt_ffi::dt_rng_range(&mut self.0, lo as u64, hi as u64)
            .unwrap()
            .try_into()
            .unwrap()
    }
    pub fn weighted(&mut self, weights: &[u64]) -> usize {
        dt_ffi::dt_rng_weighted(&mut self.0, weights).unwrap() as usize
    }
}
