use super::*;
include!("grid.rs");
pub fn collect() {
    let mut list = vec![];
    for (p, v) in admitted::layout_values() {
        list.push(p.0 as u32);
        list.extend(words(v));
    }
    save("admitted_rows", list);
    let mut table = vec![];
    for scale in [
        1f32,
        2.,
        3.,
        0.,
        0.99999,
        f32::NAN,
        f32::INFINITY,
        1.5,
        4.,
        f32::MAX,
    ] {
        let grid = BorderGrid::new(scale);
        for n in [
            0f32,
            0.01,
            0.333,
            0.5,
            0.6666,
            0.99,
            0.9999,
            1.,
            1.4,
            2.125,
            8_388_608.,
            f32::MAX,
            f32::from_bits(1),
            -0.,
            -1.,
        ] {
            let v = if n < 0. {
                V::Hairline
            } else {
                V::Factor(n.to_bits())
            };
            let applied = grid.map_or(v, |g| (g.resolve)(g.scale, v));
            let out = match applied {
                V::Hairline => 1f32.to_bits(),
                V::Factor(bits) => bits,
                _ => unreachable!(),
            };
            table.extend([
                scale.to_bits(),
                grid.is_some() as u32,
                words(v)[0],
                words(v)[1],
                out,
            ]);
        }
    }
    save("grid", table);
}
