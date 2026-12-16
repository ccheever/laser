use exact_game_3d::{Atmosphere, CloudShadow, Environment, Fill, SceneLighting, Sun};
use exact_game_core::math::Vec3;
use exact_game_sky::StormSky;
fn lanes(s: StormSky) -> [f32; 37] {
    let mut v = [0.; 37];
    for (i, c) in [
        s.toward_sun,
        s.sun_colour,
        s.zenith,
        s.horizon,
        s.storm_colour,
        s.horizon_glow_colour,
    ]
    .iter()
    .enumerate()
    {
        v[i * 4..i * 4 + 3].copy_from_slice(c)
    }
    v[3] = s.sun_illuminance;
    v[7] = s.sun_disc;
    v[19] = s.cloud_density;
    v[23] = s.horizon_glow;
    v[24..26].copy_from_slice(&s.origin_xz);
    v[26..28].copy_from_slice(&s.storm_axis_xz);
    v[28..].copy_from_slice(&[
        s.cloud_coverage,
        s.cloud_scale,
        s.cloud_speed,
        s.min_transmittance,
        s.storm_split,
        s.cloud_base_m,
        s.tick_hz,
        s.cloud_top_m,
        s.silver_lining,
    ]);
    v
}
pub fn storm() {
    let original = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for case in 0..3 {
        let mut l = SceneLighting {
            sun: Sun::new(Vec3::new(0.82, -0.24, 0.52).normalize_or_zero(), 95000.0).shadows(false),
            fill: Fill::new(Vec3::new(-0.4, -0.8, -0.3), 12000.0),
            environment: Environment::day(),
            atmosphere: Atmosphere::default(),
            cloud_shadow: CloudShadow {
                origin_xz: [0., -120.],
                storm_axis_xz: [0.92, -0.38],
                coverage: 0.72,
                scale: 0.0025,
                speed: 8.,
                min_transmittance: 0.18,
                storm_split: 0.9,
                cloud_base_m: 140.,
                tick_hz: 60.,
            },
        };
        if case == 1 {
            l.environment.zenith = [1900., 2700., 4600.];
            l.environment.horizon = [10500., 8200., 5600.];
            l.environment.sun_disc = 0.012;
        }
        if case == 2 {
            l.sun.direction = Vec3::ZERO;
            l.cloud_shadow.coverage = 0.0;
            l.cloud_shadow.cloud_base_m = 30.;
            l.cloud_shadow.tick_hz = 0.;
        }
        let base = StormSky::from_lighting(&l);
        let mut input = lanes(base);
        input[0..3].copy_from_slice(&[l.sun.direction.x, l.sun.direction.y, l.sun.direction.z]);
        input[16..24].fill(0.);
        input[28] = l.cloud_shadow.coverage;
        input[33] = l.cloud_shadow.cloud_base_m;
        input[34] = l.cloud_shadow.tick_hz;
        input[35] = 0.;
        input[36] = 0.;
        println!("pub fn test_sky_{case}() -> bool:\n\tvar s:FixedArray[f32,37]=fixed_new()");
        for (i, f) in input.iter().enumerate() {
            if f.to_bits() != 0 {
                println!("\ts[{i}]=f32_from_bits({})", f.to_bits());
            }
        }
        println!("\tif not sky_light(edit s:s.as_mut_slice()): return false");
        for (i, f) in lanes(base).iter().enumerate() {
            println!("\tif f32_to_bits(s[{i}])!={}: return false", f.to_bits());
        }
        println!("\tif sky_validate(s.as_slice())!=0: return false");
        if case == 0 {
            let mut last = lanes(base);
            let mut check = |x: StormSky| {
                let code = match std::panic::catch_unwind(|| x.validate()) {
                    Ok(()) => 0,
                    Err(err) => {
                        let msg = err
                            .downcast_ref::<&str>()
                            .copied()
                            .unwrap_or_else(|| err.downcast_ref::<String>().unwrap());
                        1 + [
                            "finite vector",
                            "finite origin",
                            "finite scalar",
                            "0 < cloud",
                            "non-negative",
                            "positive finite cloud_scale",
                            "positive finite tick_hz",
                        ]
                        .iter()
                        .position(|s| msg.contains(s))
                        .unwrap()
                    }
                };
                for (i, f) in lanes(x).iter().enumerate() {
                    if f.to_bits() != last[i].to_bits() {
                        println!("\ts[{i}]=f32_from_bits({})", f.to_bits());
                        last[i] = *f;
                    }
                }
                println!("\tif sky_validate(s.as_slice())!={code}: return false");
            };
            check(StormSky {
                sun_colour: [f32::NAN, 1., 1.],
                ..base
            });
            check(StormSky {
                toward_sun: [0., f32::INFINITY, 0.],
                ..base
            });
            check(StormSky {
                storm_axis_xz: [f32::NAN, 0.],
                ..base
            });
            check(StormSky {
                cloud_speed: f32::INFINITY,
                ..base
            });
            for f in [0., -1., 1e-10, f32::NAN] {
                check(StormSky { tick_hz: f, ..base });
                check(StormSky {
                    cloud_scale: f,
                    ..base
                });
                check(StormSky {
                    cloud_base_m: f,
                    ..base
                });
                check(StormSky {
                    cloud_density: f,
                    ..base
                });
                check(StormSky {
                    cloud_top_m: base.cloud_base_m + f,
                    ..base
                });
            }
        }
        println!("\treturn true");
    }
    std::panic::set_hook(original);
}
