fn check_lights() {
    let l = Lamp::new([1., 0.5, 0.25], 16., 4.);
    let value = k::G3Lamp {
        red: l.colour[0].to_bits(),
        green: l.colour[1].to_bits(),
        blue: l.colour[2].to_bits(),
        intensity: l.intensity.to_bits(),
        range: l.range.to_bits(),
    };
    let offset = -Vec3::Y * 2.;
    let axis = -Vec3::Y;
    let normal = Vec3::Y;
    let v = [
        offset.x, offset.y, offset.z, axis.x, axis.y, axis.z, normal.x, normal.y, normal.z,
    ]
    .map(f32::to_bits);
    let mut out = [0; 3];
    assert!(k::g3_lamp_illuminance(&value, &v, &mut out).unwrap());
    assert_eq!(out, l.illuminance(offset, normal).map(f32::to_bits));
    let s = Spot::new(l.colour, l.intensity, l.range, 0.3, 0.7);
    let a = k::G3Spot {
        lamp: 0,
        inner: s.inner.to_bits(),
        outer: s.outer.to_bits(),
    };
    assert!(k::g3_spot_illuminance(&value, &a, &v, &mut out).unwrap());
    assert_eq!(out, s.illuminance(offset, axis, normal).map(f32::to_bits));
}
