thread_local! { static FX_MATH:std::cell::Cell<[(u64,u64,u32);2]>=const{std::cell::Cell::new([(0,0,0);2])}; }
fn compared(op: usize, bits: f32, platform: f32) -> f32 {
    let diff = if bits.is_nan() && platform.is_nan() {
        0
    } else {
        bits.to_bits().abs_diff(platform.to_bits())
    };
    FX_MATH.with(|c| {
        let mut v = c.get();
        let t = &mut v[op];
        t.0 += 1;
        t.1 += u64::from(diff != 0);
        t.2 = t.2.max(diff);
        c.set(v)
    });
    bits
}
trait BorderMath {
    fn ks_powf(self, y: f32) -> f32;
    fn ks_floor(self) -> f32;
}
impl BorderMath for f32 {
    fn ks_powf(self, y: f32) -> f32 {
        compared(0, libm::powf(self, y), self.powf(y))
    }
    fn ks_floor(self) -> f32 {
        compared(1, libm::floorf(self), self.floor())
    }
}
#[doc(hidden)]
pub fn ks_fx_math() -> [(u64, u64, u32); 2] {
    FX_MATH.with(|c| c.get())
}
