// Use the exact generated FFI wrappers. The same executable must pass
// unmodified and reject each single seeded early return in isolation.
#![allow(dead_code, unused_imports, unused_macros)]
use exact_game_3d::*;
use exact_game_core::{
    data::{self as d, Data},
    math::Vec3,
};
use g3_native as k;
mod bridge;
mod encode;
mod text;
fn word(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(b[i..i + 4].try_into().unwrap())
}
fn main() {
    let x = 0.75f32;
    let u = x.to_bits();
    let m = Material::new([x; 3]);
    let v = bridge::material(m);
    assert_eq!(k::g3_material_new(u, u, u).unwrap(), v);
    macro_rules! material {
        ($f:ident, $q:expr, $($a:expr),+) => {
            assert_eq!(k::$f(&v,$($a),+).unwrap(),bridge::material($q))
        }
    }
    material!(g3_material_alpha, m.alpha(AlphaMode::CutOut(x)), 1, u);
    material!(g3_material_metallic, m.metallic(x), u);
    material!(g3_material_roughness, m.roughness(x), u);
    material!(g3_material_emissive, m.emissive([x; 3]), u, u, u);
    material!(g3_material_double_sided, m.double_sided(true), 1);
    material!(g3_material_casts, m.casts(false), 0);
    material!(g3_material_receives, m.receives(false), 0);
    material!(g3_material_grid, m.grid(x, x, x), u, u, u);
    material!(g3_material_clearcoat, m.clearcoat(x), u);
    material!(g3_material_rim, m.rim(x), u);
    material!(g3_material_sway, m.sway(x), u);
    material!(g3_material_opacity, m.opacity(x), u);
    material!(
        g3_material_surface_fx,
        m.surface_fx(SurfaceEffect::Gold),
        SurfaceEffect::Gold as u32
    );
    material!(
        g3_material_pattern,
        m.pattern(SurfacePattern::Brick, x, x),
        SurfacePattern::Brick as u32,
        u,
        u
    );
    material!(g3_material_translucency, m.translucency(x), u);
    let o = Override::default();
    assert_eq!(k::g3_override_default().unwrap(), bridge::over(o));
    let solid = || Solid::new(ShapeId(1), MaterialId(2));
    let r = bridge::solid(solid());
    assert_eq!(k::g3_solid_new(1, 2).unwrap(), r);
    assert_eq!(
        k::g3_solid_base(&r, u, u, u, u).unwrap(),
        bridge::solid(solid().base([x; 4]))
    );
    assert_eq!(
        k::g3_solid_emissive(&r, u, u, u).unwrap(),
        bridge::solid(solid().emissive([x; 3]))
    );
    let sun = Sun::new(Vec3::Y, x);
    let light = bridge::sun(&sun);
    assert_eq!(k::g3_sun_new(0, 1f32.to_bits(), 0, u).unwrap(), light);
    assert_eq!(
        k::g3_sun_colour(&light, u, u, u).unwrap(),
        bridge::sun(&Sun::new(Vec3::Y, x).colour([x; 3]))
    );
    assert_eq!(
        k::g3_sun_shadows(&light, 1).unwrap(),
        bridge::sun(&Sun::new(Vec3::Y, x).shadows(true))
    );
    let fill = Fill::new(Vec3::Y, x);
    let ambient = bridge::fill(&fill);
    assert_eq!(k::g3_fill_new(0, 1f32.to_bits(), 0, u).unwrap(), ambient);
    assert_eq!(
        k::g3_fill_colour(&ambient, u, u, u).unwrap(),
        bridge::fill(&Fill::new(Vec3::Y, x).colour([x; 3]))
    );
    let s = Shadows::new();
    let sh = bridge::shadows(s);
    assert_eq!(
        k::g3_shadow_quality_default().unwrap(),
        ShadowQuality::default() as u32
    );
    assert_eq!(k::g3_shadows_new().unwrap(), sh);
    assert_eq!(
        k::g3_shadows_default().unwrap(),
        bridge::shadows(Shadows::default())
    );
    assert_eq!(
        k::g3_shadows_cascades(&sh, 2).unwrap(),
        bridge::shadows(s.cascades(2))
    );
    assert_eq!(
        k::g3_shadows_size(&sh, 256).unwrap(),
        bridge::shadows(s.size(256))
    );
    assert_eq!(
        k::g3_shadows_distance(&sh, u).unwrap(),
        bridge::shadows(s.distance(x))
    );
    assert_eq!(
        k::g3_shadows_filter_radius(&sh, u).unwrap(),
        bridge::shadows(s.filter_radius(x))
    );
    assert_eq!(
        k::g3_shadows_quality(&sh, 1).unwrap(),
        bridge::shadows(s.quality(ShadowQuality::High))
    );
    let f = Fog::default();
    assert_eq!(
        k::g3_fog_default().unwrap(),
        k::G3Fog {
            base: f.base.to_bits(),
            density: f.density.to_bits(),
            falloff: f.falloff.to_bits()
        }
    );
    let env = Environment::day();
    let e = bridge::environment(&env);
    assert_eq!(k::g3_environment_day().unwrap(), e);
    let mut dst = [0xa5; 128];
    let a = "  a//b\r\n";
    let mut want = [0xa5; 128];
    let n = text::keep(a, &mut want);
    assert_eq!(k::g3_keep(a.as_bytes(), &mut dst).unwrap(), n as u64);
    assert_eq!(dst, want);
    assert_eq!(k::g3_kept(a.as_bytes(), &mut dst).unwrap(), n as u64);
    assert_eq!(dst, text::kept::<128>(a));
    assert_eq!(
        k::g3_shader(a.as_bytes(), false, &mut dst).unwrap(),
        n as u64
    );
    assert_eq!(dst, text::kept::<128>(a));
    assert_eq!(k::g3_list_count().unwrap() as usize, list().looks.len());
    assert_eq!(k::g3_list(0).unwrap(), list().id.0);
    let n = k::g3_list_name(0, &mut dst).unwrap() as usize;
    assert_eq!(&dst[..n], list().name.as_bytes());
    let n = k::g3_values_name(list().name.as_bytes(), &mut dst).unwrap() as usize;
    assert_eq!(&dst[..n], list().name.as_bytes());
    let (name, over) = FINISHES[0];
    let ov = bridge::over(over);
    assert_eq!(k::g3_finish_count().unwrap() as usize, FINISHES.len());
    let n = k::g3_finish_name(0, &mut dst).unwrap() as usize;
    assert_eq!(&dst[..n], name.as_bytes());
    assert_eq!(k::g3_finish(0).unwrap(), ov);
    assert_eq!(
        k::g3_override_apply(&ov, &v).unwrap(),
        bridge::material(over.apply(m))
    );
    encode::check(&m, 0.);
    encode::check_sun(&sun);
    encode::check_fill(&fill);
    encode::check_environment(&env);
    assert!(k::g3_check_sun(&light).unwrap());
    assert!(k::g3_check_fill(&ambient).unwrap());
    assert!(k::g3_check_environment(&e).unwrap());
    assert!(k::g3_check(&v, 0).unwrap());
    let fx = m.surface_fx(SurfaceEffect::Gold);
    assert_eq!(
        k::g3_pack_fx_and_pattern(&bridge::material(fx)).unwrap(),
        encode::pack_fx_and_pattern(&fx).to_bits()
    );
    assert!(k::g3_encode(&v, &mut dst).unwrap());
    assert_eq!(dst, encode::encode(&m));
    assert!(k::g3_bytes(&[u; 32], &mut dst).unwrap());
    assert_eq!(dst, encode::bytes(&[x; 32]));
    let d::Shape::Record(record) = Override::shape() else {
        panic!()
    };
    assert_eq!(k::g3_override_id().unwrap(), record.id);
    let n = k::g3_override_name(0, &mut dst).unwrap() as usize;
    assert_eq!(&dst[..n], record.fields[0].name.as_bytes());
    let d::Shape::Option(ref typ) = record.fields[0].shape else {
        panic!()
    };
    let d::Shape::Array(_, width) = **typ else {
        panic!()
    };
    assert_eq!(k::g3_override_width(0).unwrap() as usize, width as usize);
    let raw = d::encode(&over);
    let n = k::g3_override_encode(&ov, &mut dst).unwrap() as usize;
    assert_eq!(&dst[..n], raw);
    let progress = k::g3_override_read(&raw, false, &mut [0; 14]).unwrap();
    assert_eq!(progress.completed as usize, raw.len());
    shadows();
}
fn shadows() {
    let mut bytes = [0u8; 16384];
    let mut w = [0u32; 48];
    let fit = include_bytes!("fits.bin");
    let cam: [u32; 16] = std::array::from_fn(|i| word(fit, i * 4));
    let s = k::G3Shadows {
        cascades: word(fit, 64),
        size: word(fit, 68),
        distance: word(fit, 72),
        quality: word(fit, 76),
        filter_radius: word(fit, 80),
    };
    assert_eq!(
        k::g3_sun_constant(0).unwrap(),
        DEFAULT_HIGH_FILTER_RADIUS.to_bits()
    );
    assert_eq!(k::g3_cascade_room(&s).unwrap(), word(fit, 88));
    assert!(k::g3_splits(&cam, &s, &mut w).unwrap());
    for i in 0..4 {
        assert_eq!(w[i], word(fit, 92 + 4 * i));
    }
    assert!(k::g3_cascade_fit(&cam, &s, word(fit, 84), word(fit, 88), &mut w).unwrap());
    for i in 0..48 {
        assert_eq!(w[i], word(fit, 112 + 4 * i));
    }
    assert_eq!(
        k::g3_cascade_slack(&cam, &s, word(fit, 88)).unwrap(),
        (word(fit, 304) as u64) << 32 | word(fit, 308) as u64
    );
    let n = k::g3_sun_pass(1, &mut bytes).unwrap() as usize;
    assert_eq!(&bytes[..n], SHADOW_PASSES[1].as_bytes());
    let n = k::g3_shadow_receiver_wgsl(2, false, &mut bytes).unwrap() as usize;
    assert_eq!(&bytes[..n], shadow_receiver_wgsl(2).as_bytes());
    let n = k::g3_sun_core(false, &mut bytes).unwrap() as usize;
    assert_eq!(&bytes[..n], SHADOW_HIGH_CORE_WGSL.as_bytes());
    let mut strings = include_bytes!("strings.bin").as_slice();
    let mut next = || {
        let n = word(strings, 0) as usize;
        let v = &strings[4..4 + n];
        strings = &strings[4 + n..];
        v
    };
    let rows: Vec<_> = (0..21).map(|_| next()).collect();
    let n = k::g3_sun_text(1, false, &mut bytes).unwrap() as usize;
    assert_eq!(&bytes[..n], rows[4]);
    let n = k::g3_sun_fault(rows[16], 0, &mut bytes).unwrap() as usize;
    assert_eq!(&bytes[..n], rows[17]);
    let p = include_bytes!("plans.bin");
    let mut s = s;
    s.cascades = word(p, 0);
    s.size = word(p, 4);
    let n = k::g3_sun_plan(&s, word(p, 8) != 0, word(p, 12) != 0, &mut w).unwrap();
    assert_eq!(n, word(p, 16));
    for i in 0..n as usize {
        assert_eq!(w[i], word(p, 20 + i * 4));
    }
    assert_eq!(k::g3_sun_reads(s.cascades, &mut w).unwrap(), s.cascades);
    let n = k::g3_sun_entry(0, &mut bytes).unwrap() as usize;
    assert_eq!(&bytes[..n], b"lit_opaque_sun");
    assert_eq!(
        k::g3_sun_bias().unwrap(),
        ((-1.5f32).to_bits() as u64) << 32
    );
}
