include!(env!("BINDINGS"));
use exact_vector::record::*;
fn main() {
    let mut seed = 0x12345u32;
    let mut count = 0;
    for x in [0., 100., 250., 500., 1000., f32::MAX, f32::INFINITY] {
        let g = Geometry::Path(vec![Seg::Move(0., 0.), Seg::Line(x, 0.)]);
        for i in 0..1024 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let d = match i {
                0 => vec![],
                1 => vec![0.0001; 2],
                2 => vec![0.25; 2],
                3 => vec![4.; 2],
                4 => vec![f32::MAX; 2],
                _ => vec![f32::from_bits(seed); i % 13],
            };
            let code = match check_dash_budget(&g, &d) {
                Ok(()) => 0,
                Err("stroke-dasharray entry must be finite and non-negative") => 1,
                Err("stroke-dasharray period must be finite") => 2,
                Err("stroke-dasharray period is below minimum 0.25 user units") => 3,
                Err("stroke-dasharray exceeds maximum 1,000 computed dashes") => 4,
                Err(e) => panic!("{e}"),
            };
            assert_eq!(ffi::vector_check_dash_budget(x, &d).unwrap(), code);
            count += 1;
        }
    }
    println!("{count} dash checks");
}
