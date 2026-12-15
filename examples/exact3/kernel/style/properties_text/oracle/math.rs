thread_local! { static PT_MATH:std::cell::Cell<[(u64,u64,u64);2]>=const{std::cell::Cell::new([(0,0,0);2])}; }
fn compared(op: usize, bits: f64, platform: f64) -> f64 {
    let diff = if bits.is_nan() && platform.is_nan() {
        0
    } else {
        bits.to_bits().abs_diff(platform.to_bits())
    };
    PT_MATH.with(|c| {
        let mut v = c.get();
        let t = &mut v[op];
        t.0 += 1;
        t.1 += u64::from(diff != 0);
        t.2 = t.2.max(diff);
        c.set(v)
    });
    bits
}
trait RangeMath {
    fn ks_round(self) -> f64;
    fn ks_floor(self) -> f64;
}
impl RangeMath for f64 {
    fn ks_round(self) -> f64 {
        compared(0, libm::round(self), self.round())
    }
    fn ks_floor(self) -> f64 {
        compared(1, libm::floor(self), self.floor())
    }
}
#[doc(hidden)]
pub fn ks_pt_math() -> [(u64, u64, u64); 2] {
    PT_MATH.with(|c| c.get())
}
