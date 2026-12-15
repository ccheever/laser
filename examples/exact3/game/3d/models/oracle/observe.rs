#![allow(dead_code)]
use exact_game_3d::{
    AlphaMode, Environment, Fill, GrowTrack, MaterialId, ShapeId, Solid, Sun, SurfaceEffect,
    SurfacePattern,
};
use exact_game_asset::Model;
include!("material.rs");
mod producer {
    #[path = "../encode.rs"]
    pub mod encode_mod;
}
mod assets;
mod look;
mod transport;
fn main() {
    assets::harvest();
    transport::harvest();
    let mut rows = Vec::new();
    let edge = [
        0.0,
        0.001,
        0.499,
        0.5,
        1.,
        1.25,
        2.,
        2.001,
        65.,
        67.,
        6553.,
        10000.,
        -1.,
        f32::NEG_INFINITY,
        f32::INFINITY,
        f32::NAN,
        0.99,
        0.0079,
        0.003,
        -0.0,
    ];
    for (i, mask) in [
        0u32, 1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1023, 1024, 1539, 2047, 592,
    ]
    .into_iter()
    .enumerate()
    {
        for (j, &a) in edge.iter().enumerate() {
            let b = edge[(j + 5) % edge.len()];
            let mode = (i + j) % 4;
            let fx = [
                SurfaceEffect::None,
                SurfaceEffect::Rainbow,
                SurfaceEffect::Gold,
                SurfaceEffect::Shocked,
            ][mode];
            let material = [0, 17, u32::MAX, 0x1000001][j % 4];
            let row = [None, Some(0), Some(5), Some(u32::MAX)][(j + 1) % 4];
            let start = [0xff8012347fc01234, u64::MAX - 100, 3, u64::MAX][j % 4];
            let dur = [u32::MAX, 101, 400, 0][j % 4];
            let bits = (j % 16) as u32;
            let mut v = look::ModelLook::of(Model(0x8000000000000043)).material(material);
            if bits & 1 != 0 {
                v = v.base([a, b, 0.75, 1.0]);
            }
            if bits & 2 != 0 {
                v = v.emissive([b, 0.25, a]);
            }
            if bits & 4 != 0 {
                v = v.metallic(b);
            }
            if bits & 8 != 0 {
                v = v.roughness(a);
            }
            if j % 2 == 1 {
                v = v.stand_in(Solid::new(ShapeId(3), MaterialId(5)));
            }
            if mask & 1 != 0 {
                v = v.grow(GrowTrack::new(start, dur, a, b));
            }
            if mask & 2 != 0 {
                v = v.sway(a);
            }
            if mask & 4 != 0 {
                v = v.surface_fx(fx, a);
            }
            if mask & 8 != 0 {
                v = v.opacity(a);
            }
            if mask & 16 != 0 {
                v = v.clearcoat(a);
            }
            if mask & 32 != 0 {
                v = v.rim(a);
            }
            if mask & 64 != 0 {
                v = v.distance_range(a, b);
            }
            if mask & 128 != 0 {
                v = v.all_materials();
            }
            if mask & 256 != 0 {
                v = v.cast_shadows(false);
            }
            if mask & 512 != 0 {
                v = v.translucency(a);
            }
            if mask & 1024 != 0 {
                v = v.cast_shadows(true);
            }
            let end = v.grow_end().map(|t| t.0).unwrap_or_default();
            let flags = u32::from(v.casts_shadows())
                | (u32::from(v.grow_end().is_some()) << 1)
                | (u32::from(v.animated_surface()) << 2)
                | (u32::from(v.has_effects()) << 3);
            for w in [
                mask,
                bits,
                a.to_bits(),
                b.to_bits(),
                mode as u32,
                v.material,
                start as u32,
                (start >> 32) as u32,
                dur,
                row.unwrap_or(0),
                u32::from(v.stand_in.is_some()),
                flags,
                end as u32,
                (end >> 32) as u32,
                v.model.0 as u32,
                (v.model.0 >> 32) as u32,
            ] {
                rows.extend(w.to_le_bytes());
            }
            v.fx.observe(&mut rows);
            rows.extend(v.pack_override(row));
        }
    }
    std::fs::write("look.bin", rows).unwrap();
}
