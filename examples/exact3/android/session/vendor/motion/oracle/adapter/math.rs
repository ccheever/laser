//! Deterministic math through K.
use laser_motion as k;
/// The version defining this profile.
pub const LIBM_PINNED_VERSION: &str = "0.2.16";

/// Deterministic exp.
pub fn exp(x: f64) -> f64 {
    k::motion_math_exp(x).unwrap()
}

/// Deterministic expm1.
pub fn expm1(x: f64) -> f64 {
    k::motion_math_expm1(x).unwrap()
}

/// Deterministic sin.
pub fn sin(x: f64) -> f64 {
    k::motion_math_sin(x).unwrap()
}

/// Deterministic cos.
pub fn cos(x: f64) -> f64 {
    k::motion_math_cos(x).unwrap()
}

/// Deterministic ln.
pub fn ln(x: f64) -> f64 {
    k::motion_math_ln(x).unwrap()
}

/// Deterministic sqrt.
pub fn sqrt(x: f64) -> f64 {
    k::motion_math_sqrt(x).unwrap()
}
