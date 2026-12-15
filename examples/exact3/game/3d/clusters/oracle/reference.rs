// These carriers forward every sample in the original unit tests to
// the stock library and append the complete input and result.
use exact_game_3d as stock;
use exact_game_core::math::Vec3;
use std::cell::RefCell;
thread_local! {static SAMPLES:RefCell<Vec<u8>>=RefCell::new(Vec::new());}
#[derive(Clone, Copy)]
struct Lamp {
    colour: [f32; 3],
    intensity: f32,
    range: f32,
}
#[derive(Clone, Copy)]
struct Spot {
    lamp: Lamp,
    inner: f32,
    outer: f32,
}
fn record(s: Spot, spot: bool, d: Vec3, a: Vec3, n: Vec3) -> [f32; 3] {
    let l = s.lamp;
    let c = if spot {
        stock::Spot::new(l.colour, l.intensity, l.range, s.inner, s.outer).illuminance(d, a, n)
    } else {
        stock::Lamp::new(l.colour, l.intensity, l.range).illuminance(d, n)
    };
    SAMPLES.with(|buf| {
        let mut data = buf.borrow_mut();
        data.extend((spot as u32).to_le_bytes());
        for f in l
            .colour
            .into_iter()
            .chain([
                l.intensity,
                l.range,
                s.inner,
                s.outer,
                d.x,
                d.y,
                d.z,
                a.x,
                a.y,
                a.z,
                n.x,
                n.y,
                n.z,
            ])
            .chain(c)
        {
            data.extend(f.to_bits().to_le_bytes());
        }
    });
    c
}
impl Lamp {
    fn new(colour: [f32; 3], intensity: f32, range: f32) -> Self {
        Self {
            colour,
            intensity,
            range,
        }
    }
    fn illuminance(self, d: Vec3, n: Vec3) -> [f32; 3] {
        record(
            Spot {
                lamp: self,
                inner: 0.,
                outer: 0.,
            },
            false,
            d,
            Vec3::ZERO,
            n,
        )
    }
}
impl Spot {
    fn new(colour: [f32; 3], i: f32, r: f32, inner: f32, outer: f32) -> Self {
        Self {
            lamp: Lamp::new(colour, i, r),
            inner,
            outer,
        }
    }
    fn illuminance(self, d: Vec3, a: Vec3, n: Vec3) -> [f32; 3] {
        record(self, true, d, a, n)
    }
}
include!("calls.rs");
fn main() {
    point_sample_includes_range_incidence_and_distance_floor();
    spot_interpolates_in_cosines_and_emits_only_forward();
    spot_keeps_full_intensity_inside_the_inner_cone_at_close_range();
    let documented = Spot::new([1.; 3], 16., 4., 0.3, 0.7);
    assert_eq!(
        documented.illuminance(-Vec3::Y * 2., -Vec3::Y, Vec3::Y),
        [3.515625; 3]
    );
    for distance in [0.00001f32, 0.01, 0.25, 4.] {
        for bits in [
            distance.to_bits() - 1,
            distance.to_bits(),
            distance.to_bits() + 1,
        ] {
            let d = Vec3::X * f32::from_bits(bits);
            documented.lamp.illuminance(d, -Vec3::X);
            documented.illuminance(d, Vec3::X, -Vec3::X);
        }
    }
    // Exact range must return positive zero without evaluating colour.
    Lamp::new([-1.0, 0.0, 1.], 1., 1.).illuminance(Vec3::X, -Vec3::X);
    documented.lamp.illuminance(Vec3::X, Vec3::Y);
    documented.lamp.illuminance(Vec3::X, -Vec3::Y);
    let mut seed = 0x6182cbf1u32;
    let mut pick = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    for i in 0..96 {
        let d = Vec3::new(pick() - 0.5, pick() * 2., pick() - 0.5);
        let n = Vec3::new(pick() - 0.5, 0. - pick(), pick() - 0.5).normalize_or_zero();
        let axis = Vec3::new(pick() - 0.5, pick(), pick() - 0.5).normalize_or_zero();
        let s = Spot::new(
            [pick() * 2., pick(), pick() * 4.],
            pick() * 64.,
            pick() * 4.,
            pick() * 0.5,
            0.5 + pick(),
        );
        if i % 3 == 0 {
            s.lamp.illuminance(d, n);
        } else {
            s.illuminance(d, axis, n);
        }
    }
    SAMPLES.with(|buf| std::fs::write("lux.bin", &*buf.borrow()).unwrap());
}
