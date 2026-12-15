use caltrain_math_oracle as m;
fn report(name: &str, samples: impl Iterator<Item = (f64, f64)>) {
    let (mut n, mut changed, mut largest) = (0, 0, 0);
    for (a, b) in samples {
        n += 1;
        if a.is_nan() && b.is_nan() {
            continue;
        }
        let delta = a.to_bits().abs_diff(b.to_bits());
        if delta > 0 {
            changed += 1;
        }
        largest = largest.max(delta);
    }
    println!("{name} {n} {changed} {largest}");
}
fn main() {
    let xs = (-4096..=4096).map(|i| i as f64 / 4096.);
    report(
        "sin",
        xs.clone().map(|x| {
            let v = x * std::f64::consts::PI;
            (v.sin(), m::sin(v))
        }),
    );
    report(
        "cos",
        xs.clone().map(|x| {
            let v = x * std::f64::consts::PI;
            (v.cos(), m::cos(v))
        }),
    );
    report("asin", xs.clone().map(|x| (x.asin(), m::asin(x))));
    report("sqrt", xs.map(|x| (x.abs().sqrt(), m::sqrt(x.abs()))));
    report(
        "distance_m",
        (-9000..=9000).map(|i| {
            let a = (i as f64 / 100., -121.);
            let b = (37.3947, -122.0763);
            (caltrain_data::distance_m(a, b), m::distance(a, b))
        }),
    );
}
