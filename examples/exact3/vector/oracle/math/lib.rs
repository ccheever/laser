// The scratch copy calls the same operation twice on each input. The
// platform measurement never feeds the next step of the reference.
fn record(name: &str, distance: Option<u64>) {
    match distance {
        Some(n) => eprintln!("math\t{name}\t{n}"),
        None => eprintln!("math\t{name}\tclass"),
    }
}
macro_rules! compare {
    ($name:ident, $float:ty, $sign:expr) => {
        fn $name(name: &str, lib: $float, platform: $float) -> $float {
            let order = |v: $float| {
                let bits = v.to_bits();
                if v.is_sign_negative() {
                    !bits
                } else {
                    bits ^ $sign
                }
            };
            let distance = if lib.is_nan() || platform.is_nan() {
                (lib.is_nan() && platform.is_nan()).then_some(0)
            } else {
                Some(u64::from(order(lib).abs_diff(order(platform))))
            };
            record(name, distance);
            lib
        }
    };
}
compare!(double, f64, 1_u64 << 63);
compare!(single, f32, 1_u32 << 31);

pub trait Measured: Sized {
    fn port_hypot(self, y: Self) -> Self;
}
impl Measured for f32 {
    fn port_hypot(self, y: Self) -> Self {
        single("hypotf", libm::hypotf(self, y), self.hypot(y))
    }
}
impl Measured for f64 {
    fn port_hypot(self, y: Self) -> Self {
        double("hypot", libm::hypot(self, y), self.hypot(y))
    }
}
pub trait Angles: Sized {
    fn port_sin_cos(self) -> (Self, Self);
    fn port_sin(self) -> Self;
    fn port_cos(self) -> Self;
    fn port_tan(self) -> Self;
    fn port_sqrt(self) -> Self;
    fn port_acos(self) -> Self;
    fn port_atan2(self, x: Self) -> Self;
}
impl Angles for f64 {
    fn port_sin_cos(self) -> (Self, Self) {
        let (s, c) = libm::sincos(self);
        let (a, b) = self.sin_cos();
        (double("sincos.sin", s, a), double("sincos.cos", c, b))
    }
    fn port_sin(self) -> Self {
        double("sin", libm::sin(self), self.sin())
    }
    fn port_cos(self) -> Self {
        double("cos", libm::cos(self), self.cos())
    }
    fn port_tan(self) -> Self {
        double("tan", libm::tan(self), self.tan())
    }
    fn port_sqrt(self) -> Self {
        double("sqrt", libm::sqrt(self), self.sqrt())
    }
    fn port_acos(self) -> Self {
        double("acos", libm::acos(self), self.acos())
    }
    fn port_atan2(self, x: Self) -> Self {
        double("atan2", libm::atan2(self, x), self.atan2(x))
    }
}
