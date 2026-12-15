use exact_game_core::math::Vec3;
use std::panic::catch_unwind;

fn floats(data: &mut Vec<u8>, values: &[f32]) {
    for value in values {
        word(data, value.to_bits())
    }
}

fn material(data: &mut Vec<u8>, m: Material) {
    floats(data, &m.base);
    floats(data, &[m.metallic, m.roughness]);
    floats(data, &m.emissive);
    let (tag, cutoff) = match m.alpha {
        AlphaMode::Opaque => (0, 0.0),
        AlphaMode::CutOut(x) => (1, x),
        AlphaMode::Blended => (2, 0.0),
    };
    word(data, tag);
    word(data, cutoff.to_bits());
    for b in [m.double_sided, m.casts, m.receives] {
        word(data, b as u32)
    }
    floats(data, &m.grid);
    floats(data, &[m.clearcoat, m.rim, m.sway, m.opacity]);
    word(data, m.surface_fx as u32);
    word(data, m.pattern as u32);
    floats(data, &[m.pattern_scale, m.pattern_strength, m.translucency]);
}
fn over(data: &mut Vec<u8>, o: Override) {
    let mut mask = 0;
    for (i, has) in [
        o.base.is_some(),
        o.metallic.is_some(),
        o.roughness.is_some(),
        o.clearcoat.is_some(),
        o.translucency.is_some(),
        o.pattern_scale.is_some(),
        o.pattern_strength.is_some(),
        o.emissive.is_some(),
    ]
    .into_iter()
    .enumerate()
    {
        mask |= (has as u32) << i;
    }
    word(data, mask);
    floats(data, &o.base.unwrap_or_default());
    for field in [
        o.metallic,
        o.roughness,
        o.clearcoat,
        o.translucency,
        o.pattern_scale,
        o.pattern_strength,
    ] {
        word(data, field.unwrap_or_default().to_bits());
    }
    floats(data, &o.emissive.unwrap_or_default());
}

fn surface(data: &mut Vec<u8>, m: Material, o: Override) {
    material(data, m);
    over(data, o);
    let v = o.apply(m);
    material(data, v);
    let cutoff = match v.alpha {
        AlphaMode::CutOut(x) => x,
        _ => 0.0,
    };
    let valid = catch_unwind(|| encode::check(&v, cutoff)).is_ok();
    assert_eq!(catch_unwind(|| Solids::new().material(v)).is_ok(), valid);
    word(data, valid as u32);
    word(data, encode::pack_fx_and_pattern(&v).to_bits());
    data.extend(encode::encode(&v));
}

fn surfaces(seed: &mut u32) {
    std::panic::set_hook(Box::new(|_| {}));
    let mut rows = Vec::new();
    let mut names = Vec::new();
    let (m, broken) = finish_inputs();
    let plain = Material::new([1.; 3]);
    let empty = Override::default();
    surface(&mut rows, m, empty);
    surface(&mut rows, plain, broken);
    for &(name, o) in FINISHES {
        word(&mut names, name.len() as u32);
        let mut bytes = [0; 12];
        bytes[..name.len()].copy_from_slice(name.as_bytes());
        names.extend(bytes);
        over(&mut names, o);
        surface(&mut rows, m, o);
    }
    for v in docs() {
        surface(&mut rows, v, empty);
    }
    let fx = [
        SurfaceEffect::None,
        SurfaceEffect::Rainbow,
        SurfaceEffect::Gold,
        SurfaceEffect::Shocked,
    ];
    use SurfacePattern::*;
    let patterns = [
        None, Stone, Brick, Planks, Shingles, Stucco, Cobble, Grass, Water, TimberX, TimberY,
        TimberZ,
    ];
    let middle = Material::new([0.5; 3]);
    for effect in fx {
        surface(&mut rows, middle.surface_fx(effect), empty);
    }
    for &p in &patterns[1..] {
        surface(
            &mut rows,
            middle
                .surface_fx(SurfaceEffect::Gold)
                .pattern(p, 1.5, 0.75)
                .translucency(0.6),
            empty,
        );
    }
    surface(&mut rows, middle.pattern(Stone, 0., 0.5), empty);
    surface(&mut rows, middle.translucency(1.5), empty);
    for mask in 0..256 {
        let mut f = || (random(seed) >> 8) as f32 / 16777216.0;
        let v = Material::new([f(), f(), f()])
            .roughness(f())
            .metallic(f())
            .emissive([f(), f(), f()])
            .alpha(match mask % 3 {
                0 => AlphaMode::Opaque,
                1 => AlphaMode::CutOut(f()),
                _ => AlphaMode::Blended,
            })
            .double_sided(mask & 1 != 0)
            .casts(mask & 2 != 0)
            .receives(mask & 4 != 0)
            .grid(f(), f(), f())
            .clearcoat(f())
            .rim(f())
            .sway(f())
            .opacity(f())
            .surface_fx(fx[mask % 4])
            .pattern(patterns[mask % 12], f() * 20., f())
            .translucency(f());
        let o = Override {
            base: (mask & 1 != 0).then_some([f(), f(), f(), f()]),
            metallic: (mask & 2 != 0).then_some(f()),
            roughness: (mask & 4 != 0).then_some(f()),
            clearcoat: (mask & 8 != 0).then_some(f()),
            translucency: (mask & 16 != 0).then_some(f()),
            pattern_scale: (mask & 32 != 0).then_some(f() * 25.),
            pattern_strength: (mask & 64 != 0).then_some(f()),
            emissive: (mask & 128 != 0).then_some([f(), f(), f()]),
        };
        surface(&mut rows, v, o);
    }
    let mut lights = Vec::new();
    for bits in [
        0, 0x80000000, 1, 0x80000001, 0x3f800000, 0x3f800001, 0x7f7fffff, 0x7f800000, 0xff800000,
        0x7fc01234, 0xbf800000, 0x3e400000, 0x3f000000, 0x417dffff, 0x417e0000,
    ] {
        let x = f32::from_bits(bits);
        for i in 0..14 {
            let mut v = middle.pattern(Brick, 2., 0.5);
            match i {
                0..=3 => v.base[i] = x,
                4 => v.metallic = x,
                5 => v.roughness = x,
                6 => v.clearcoat = x,
                7 => v.alpha = AlphaMode::CutOut(x),
                8 => v.pattern_strength = x,
                9 => v.translucency = x,
                10 => v.pattern_scale = x,
                _ => v.emissive[i - 11] = x,
            }
            surface(&mut rows, v, empty);
        }
        for i in 0..14 {
            let mut a = [1.; 14];
            a[i] = x;
            let dir = if i < 3 {
                Vec3::new(a[0], a[1], a[2])
            } else {
                Vec3::new(x, 0., 0.)
            };
            let sun = Sun::new(dir, a[6])
                .colour([a[3], a[4], a[5]])
                .shadows(i % 2 == 0);
            let fill = Fill::new(dir, sun.illuminance).colour(sun.colour);
            let sky = Environment {
                zenith: [a[0], a[1], a[2]],
                horizon: [a[3], a[4], a[5]],
                ground: [a[6], a[7], a[8]],
                sun_disc: a[9],
                ambient: a[10],
                fog: Fog {
                    density: a[11],
                    falloff: a[12],
                    base: a[13],
                },
            };
            floats(&mut lights, &[dir.x, dir.y, dir.z]);
            floats(&mut lights, &sun.colour);
            word(&mut lights, sun.illuminance.to_bits());
            word(&mut lights, sun.shadows as u32);
            floats(&mut lights, &a);
            word(
                &mut lights,
                catch_unwind(|| encode::check_sun(&sun)).is_ok() as u32,
            );
            word(
                &mut lights,
                catch_unwind(|| encode::check_fill(&fill)).is_ok() as u32,
            );
            word(
                &mut lights,
                catch_unwind(|| encode::check_environment(&sky)).is_ok() as u32,
            );
        }
    }
    std::fs::write("surface.bin", rows).unwrap();
    std::fs::write("finish.bin", names).unwrap();
    std::fs::write("light.bin", lights).unwrap();
    let mut defaults = Vec::new();
    material(&mut defaults, Material::new([0.2, 0.6, 0.9]));
    over(&mut defaults, empty);
    let env = Environment::day();
    for v in [env.zenith, env.horizon, env.ground] {
        floats(&mut defaults, &v);
    }
    floats(
        &mut defaults,
        &[
            env.sun_disc,
            env.ambient,
            env.fog.density,
            env.fog.falloff,
            env.fog.base,
        ],
    );
    let d = Vec3::new(0.5, -1., 2.);
    let sun = Sun::new(d, 150.);
    let fill = Fill::new(d, 150.);
    floats(&mut defaults, &[d.x, d.y, d.z]);
    floats(&mut defaults, &sun.colour);
    word(&mut defaults, sun.illuminance.to_bits());
    word(&mut defaults, sun.shadows as u32);
    floats(&mut defaults, &[d.x, d.y, d.z]);
    floats(&mut defaults, &fill.colour);
    word(&mut defaults, fill.illuminance.to_bits());
    let solid = Solid::new(ShapeId(19), MaterialId(23));
    for s in [
        solid.clone(),
        solid.base([1., 2., 3., 0.5]).emissive([4., 5., 6.]),
    ] {
        word(&mut defaults, s.shape.0);
        word(&mut defaults, s.material.0);
        over(&mut defaults, s.over);
    }
    for s in [
        Shadows::default(),
        Shadows::new()
            .cascades(2)
            .size(512)
            .distance(18.)
            .quality(ShadowQuality::High)
            .filter_radius(1.5),
    ] {
        word(&mut defaults, s.cascades);
        word(&mut defaults, s.size);
        word(&mut defaults, s.distance.to_bits());
        word(&mut defaults, s.quality as u32);
        word(&mut defaults, s.filter_radius.to_bits());
    }
    assert_eq!(ShadowQuality::default(), Shadows::default().quality);
    let fog = Fog::default();
    floats(&mut defaults, &[fog.density, fog.falloff, fog.base]);
    defaults.extend(list().id.0.to_le_bytes());
    for row in list().looks {
        defaults.extend(row.id.to_le_bytes());
    }
    let only = Solid::new(ShapeId(19), MaterialId(23)).emissive([4., 5., 6.]);
    word(&mut defaults, only.shape.0);
    word(&mut defaults, only.material.0);
    over(&mut defaults, only.over);
    std::fs::write("defaults.bin", defaults).unwrap();
}
