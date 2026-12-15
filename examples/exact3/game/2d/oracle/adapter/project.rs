pub(super) fn project(
    points: [u32; 10],
    mut call: impl FnMut(Vec3) -> Option<[f32; 3]>,
    layer: i32,
    tint: [u8; 4],
) -> Option<Placed> {
    let mut out = [0; 5];
    let mut request = crate::g2::g2_projection(crate::last_zero(),0, true, 0, 0, 0, &mut out).unwrap();
    loop {
        match request {
            0 => return None,
            6 => {
                let [a, b, c, d, z] = out.map(f32::from_bits);
                return Some(Placed::new([a, b, c, d], z).layer(layer).tint(tint));
            }
            1..=5 => {
                let i = (request as usize - 1) * 2;
                let result = call(Vec3::new(
                    f32::from_bits(points[i]),
                    f32::from_bits(points[i + 1]),
                    0.0,
                ));
                let [x, y, z] = result.unwrap_or_default().map(f32::to_bits);
                request =
                    crate::g2::g2_projection(crate::last_zero(),request, result.is_some(), x, y, z, &mut out).unwrap();
            }
            _ => unreachable!(),
        }
    }
}
pub(super) fn corners(bounds: [f32; 4]) -> [u32; 10] {
    let mut data = [0; 10];
    assert!(crate::g2::g2_corners(&bounds.map(f32::to_bits), &mut data).unwrap());
    data
}
