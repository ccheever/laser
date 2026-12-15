static KS_STATS: std::sync::Mutex<[(u64, u64, u64); 6]> = std::sync::Mutex::new([(0, 0, 0); 6]);
pub fn ks_gradient_stats() -> [(u64, u64, u64); 6] {
    *KS_STATS.lock().unwrap()
}
fn ks_cmp(i: usize, a: f32, b: f32) -> f32 {
    let mut stats = KS_STATS.lock().unwrap();
    let r = &mut stats[i];
    let ord = |v: u32| if v >> 31 != 0 { !v } else { v | 0x80000000 };
    r.0 += 1;
    if !(a.is_nan() && b.is_nan()) && a.to_bits() != b.to_bits() {
        r.1 += 1;
        r.2 = r.2.max(ord(a.to_bits()).abs_diff(ord(b.to_bits())) as u64);
    }
    b
}
trait GradientMath: Sized {
    fn ks_sin_cos(self) -> (Self, Self);
    fn ks_hypot(self, x: Self) -> Self;
    fn ks_ceil(self) -> Self;
    fn ks_floor(self) -> Self;
    fn ks_round(self) -> Self;
}
impl GradientMath for f32 {
    fn ks_sin_cos(self) -> (Self, Self) {
        let (a, b) = self.sin_cos();
        let (c, d) = libm::sincosf(self);
        (ks_cmp(0, a, c), ks_cmp(1, b, d))
    }
    fn ks_hypot(self, x: Self) -> Self {
        ks_cmp(2, self.hypot(x), libm::hypotf(self, x))
    }
    fn ks_ceil(self) -> Self {
        ks_cmp(3, self.ceil(), libm::ceilf(self))
    }
    fn ks_floor(self) -> Self {
        ks_cmp(4, self.floor(), libm::floorf(self))
    }
    fn ks_round(self) -> Self {
        ks_cmp(5, self.round(), libm::roundf(self))
    }
}
