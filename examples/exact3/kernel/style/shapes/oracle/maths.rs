static STATS: std::sync::Mutex<[(u64, u64, u64); 9]> = std::sync::Mutex::new([(0, 0, 0); 9]);
pub fn ks_stats() -> [(u64, u64, u64); 9] {
    *STATS.lock().unwrap()
}
fn note(i: usize, a: u64, b: u64) {
    let mut m = STATS.lock().unwrap();
    let r = &mut m[i];
    r.0 += 1;
    let nan = |bits: u64| {
        if i < 2 {
            f32::from_bits(u32::try_from(bits).unwrap()).is_nan()
        } else {
            f64::from_bits(bits).is_nan()
        }
    };
    if nan(a) && nan(b) {
        return;
    }
    let ordered = |v: u64| if v >> 63 != 0 { !v } else { v | (1 << 63) };
    if a != b {
        r.1 += 1;
        r.2 = r.2.max(ordered(a).abs_diff(ordered(b)))
    }
}
trait KMath: Sized {
    fn ks_powf(self, b: Self) -> Self;
    fn ks_ceil(self) -> Self;
}
impl KMath for f32 {
    fn ks_powf(self, b: Self) -> Self {
        let r = libm::powf(self, b);
        let p = self.powf(b);
        note(0, p.to_bits() as u64, r.to_bits() as u64);
        r
    }
    fn ks_ceil(self) -> Self {
        let r = libm::ceilf(self);
        note(1, self.ceil().to_bits() as u64, r.to_bits() as u64);
        r
    }
}
trait KArc: Sized {
    fn ks_sin_cos(self) -> (Self, Self);
    fn ks_hypot(self, b: Self) -> Self;
    fn ks_tan(self) -> Self;
    fn ks_acos(self) -> Self;
    fn ks_sqrt(self) -> Self;
    fn ks_ceil(self) -> Self;
}
impl KArc for f64 {
    fn ks_sin_cos(self) -> (Self, Self) {
        let p = self.sin_cos();
        let r = libm::sincos(self);
        note(2, p.0.to_bits(), r.0.to_bits());
        note(3, p.1.to_bits(), r.1.to_bits());
        r
    }
    fn ks_hypot(self, b: Self) -> Self {
        let r = libm::hypot(self, b);
        note(4, self.hypot(b).to_bits(), r.to_bits());
        r
    }
    fn ks_tan(self) -> Self {
        let r = libm::tan(self);
        note(5, self.tan().to_bits(), r.to_bits());
        r
    }
    fn ks_acos(self) -> Self {
        let r = libm::acos(self);
        note(6, self.acos().to_bits(), r.to_bits());
        r
    }
    fn ks_sqrt(self) -> Self {
        let r = libm::sqrt(self);
        note(7, self.sqrt().to_bits(), r.to_bits());
        r
    }
    fn ks_ceil(self) -> Self {
        let r = libm::ceil(self);
        note(8, self.ceil().to_bits(), r.to_bits());
        r
    }
}
