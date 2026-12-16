mod metadata;
mod storm;
use exact_game_sky::VolumetricVortex as V;
fn main() {
    storm::storm();
    metadata::emit();
    println!("pub fn test_vortex() -> bool:\n\tvar v: FixedArray[f32,32]=fixed_new()");
    let x = V::default();
    let mut row = [
        x.origin_base_r,
        x.funnel_shape,
        x.sun_dir_density,
        x.sun_colour_silver,
        x.core_colour_dust_r,
        x.dust_colour_dust_h,
        x.wall_cloud,
        x.haze_colour_enable,
    ];
    let errors = [
        "",
        "VolumetricVortex contains non-finite parameters",
        "VolumetricVortex base_radius_m must be positive",
        "VolumetricVortex top_radius_m and height_m must be positive",
        "VolumetricVortex density must be positive when enabled",
    ];
    let mut prev = [0u32; 32];
    let mut emit = |r: [[f32; 4]; 8]| {
        let x = V {
            origin_base_r: r[0],
            funnel_shape: r[1],
            sun_dir_density: r[2],
            sun_colour_silver: r[3],
            core_colour_dust_r: r[4],
            dust_colour_dust_h: r[5],
            wall_cloud: r[6],
            haze_colour_enable: r[7],
        };
        let error = x.validate().err().unwrap_or_default();
        let code = errors.iter().position(|s| *s == error).unwrap();
        for (i, f) in r.into_iter().flatten().enumerate() {
            if prev[i] != f.to_bits() {
                println!("\tv[{i}]=f32_from_bits({})", f.to_bits());
                prev[i] = f.to_bits();
            }
        }
        println!("\tif sky_vortex_validate(v.as_slice())!={code}: return false");
    };
    println!("\tif not sky_vortex_default(edit v:v.as_mut_slice()): return false");
    for (i, x) in row.into_iter().flatten().enumerate() {
        println!("\tif f32_to_bits(v[{i}])!={}: return false", x.to_bits());
    }
    emit(row);
    for (i, a) in [
        (0, [0., 0., -100., 0.]),
        (1, [40., -10., 4., 5.]),
        (2, [-0.8, 0.2, -0.5, 0.]),
    ] {
        let mut r = row;
        r[i] = a;
        emit(r);
    }
    let mut seed = 733u32;
    for i in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        for f in [0., -1., f32::NAN, f32::INFINITY, f32::from_bits(seed)] {
            let mut r = row;
            r[i / 4][i % 4] = f;
            emit(r);
        }
    }
    row[0][3] = 0.;
    for f in [-1., 0., 1e-30] {
        row[7][3] = f;
        emit(row)
    }
    println!("\treturn true");
}
