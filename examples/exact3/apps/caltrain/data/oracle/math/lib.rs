// The same operation order as distance_m, with portable trig functions.
pub use libm::{asin, cos, sin, sqrt};
pub fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (x, y) = (a.0.to_radians(), b.0.to_radians());
    let u = sin((y - x) / 2.);
    let v = sin((b.1.to_radians() - a.1.to_radians()) / 2.);
    let h = u * u + cos(x) * cos(y) * (v * v);
    12742000. * asin(sqrt(h))
}
