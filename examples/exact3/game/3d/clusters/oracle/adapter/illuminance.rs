use super::{Lamp, Spot};
use exact_game_core::math::Vec3;
use g3_native as k;

pub(super) fn lamp(l: Lamp) -> k::G3Lamp {
    k::G3Lamp {
        red: l.colour[0].to_bits(),
        green: l.colour[1].to_bits(),
        blue: l.colour[2].to_bits(),
        intensity: l.intensity.to_bits(),
        range: l.range.to_bits(),
    }
}
fn rays(o: Vec3, a: Vec3, n: Vec3) -> [u32; 9] {
    [o.x, o.y, o.z, a.x, a.y, a.z, n.x, n.y, n.z].map(f32::to_bits)
}
impl Lamp {
    // LAMP_DOC
    pub fn illuminance(self, offset: Vec3, normal: Vec3) -> [f32; 3] {
        let mut lux = [0; 3];
        assert!(
            k::g3_lamp_illuminance(&lamp(self), &rays(offset, Vec3::ZERO, normal), &mut lux)
                .unwrap()
        );
        lux.map(f32::from_bits)
    }
}
impl Spot {
    // SPOT_DOC
    pub fn illuminance(self, offset: Vec3, axis: Vec3, normal: Vec3) -> [f32; 3] {
        let mut lux = [0; 3];
        let angle = k::G3Spot {
            lamp: 0,
            inner: self.inner.to_bits(),
            outer: self.outer.to_bits(),
        };
        assert!(k::g3_spot_illuminance(
            &lamp(self.lamp),
            &angle,
            &rays(offset, axis, normal),
            &mut lux
        )
        .unwrap());
        lux.map(f32::from_bits)
    }
}
