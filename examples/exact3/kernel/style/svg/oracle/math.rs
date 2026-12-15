thread_local! {static KS_SQRT:std::cell::Cell<(u64,u64,u32)>=const{std::cell::Cell::new((0,0,0))};}
trait SvgMath {
    fn ks_sqrt(self) -> Self;
}
impl SvgMath for f32 {
    fn ks_sqrt(self) -> Self {
        let result = libm::sqrtf(self);
        let native = self.sqrt();
        let diff = if native.is_nan() && result.is_nan() {
            0
        } else {
            result.to_bits().abs_diff(native.to_bits())
        };
        KS_SQRT.with(|c| {
            let (n, d, u) = c.get();
            c.set((n + 1, d + u64::from(diff > 0), u.max(diff)))
        });
        result
    }
}
#[doc(hidden)]
pub fn ks_sqrt_stats() -> (u64, u64, u32) {
    KS_SQRT.with(|c| c.get())
}
