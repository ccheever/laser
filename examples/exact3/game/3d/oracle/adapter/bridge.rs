// Typed transport only. Copy float words verbatim at the ABI boundary.
use crate::*;
use exact_game_core::math::Vec3;
const fn f(bits: u32) -> f32 {
    f32::from_bits(bits)
}
use g3_native as k;

pub(crate) fn material(v: Material) -> k::G3Material {
    let (alpha, cutoff) = match v.alpha {
        AlphaMode::Opaque => (0, 0),
        AlphaMode::CutOut(x) => (1, x.to_bits()),
        AlphaMode::Blended => (2, 0),
    };
    let [base_r, base_g, base_b, base_a] = v.base.map(f32::to_bits);
    let [emissive_r, emissive_g, emissive_b] = v.emissive.map(f32::to_bits);
    let [grid_cell, grid_width, grid_darken] = v.grid.map(f32::to_bits);
    k::G3Material {
        base_r,
        base_g,
        base_b,
        base_a,
        metallic: v.metallic.to_bits(),
        roughness: v.roughness.to_bits(),
        emissive_r,
        emissive_g,
        emissive_b,
        alpha,
        cutoff,
        double_sided: v.double_sided.into(),
        casts: v.casts.into(),
        receives: v.receives.into(),
        grid_cell,
        grid_width,
        grid_darken,
        clearcoat: v.clearcoat.to_bits(),
        rim: v.rim.to_bits(),
        sway: v.sway.to_bits(),
        opacity: v.opacity.to_bits(),
        surface_fx: v.surface_fx as u32,
        pattern: v.pattern as u32,
        pattern_scale: v.pattern_scale.to_bits(),
        pattern_strength: v.pattern_strength.to_bits(),
        translucency: v.translucency.to_bits(),
    }
}
pub(crate) fn from_material(m: k::G3Material) -> Material {
    use SurfaceEffect as E;
    use SurfacePattern as P;
    Material {
        base: [m.base_r, m.base_g, m.base_b, m.base_a].map(f),
        metallic: f(m.metallic),
        roughness: f(m.roughness),
        emissive: [m.emissive_r, m.emissive_g, m.emissive_b].map(f),
        alpha: match m.alpha {
            0 => AlphaMode::Opaque,
            1 => AlphaMode::CutOut(f(m.cutoff)),
            2 => AlphaMode::Blended,
            _ => unreachable!(),
        },
        double_sided: m.double_sided != 0,
        casts: m.casts != 0,
        receives: m.receives != 0,
        grid: [m.grid_cell, m.grid_width, m.grid_darken].map(f),
        clearcoat: f(m.clearcoat),
        rim: f(m.rim),
        sway: f(m.sway),
        opacity: f(m.opacity),
        surface_fx: [E::None, E::Rainbow, E::Gold, E::Shocked][m.surface_fx as usize],
        pattern: [
            P::None,
            P::Stone,
            P::Brick,
            P::Planks,
            P::Shingles,
            P::Stucco,
            P::Cobble,
            P::Grass,
            P::Water,
            P::TimberX,
            P::TimberY,
            P::TimberZ,
        ][m.pattern as usize],
        pattern_scale: f(m.pattern_scale),
        pattern_strength: f(m.pattern_strength),
        translucency: f(m.translucency),
    }
}

pub(crate) fn over(o: Override) -> k::G3Override {
    let [base_r, base_g, base_b, base_a] = o.base.unwrap_or_default().map(f32::to_bits);
    let [emissive_r, emissive_g, emissive_b] = o.emissive.unwrap_or_default().map(f32::to_bits);
    let mask = [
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
    .fold(0, |n, (i, b)| n | ((b as u32) << i));
    k::G3Override {
        mask,
        base_r,
        base_g,
        base_b,
        base_a,
        metallic: o.metallic.unwrap_or_default().to_bits(),
        roughness: o.roughness.unwrap_or_default().to_bits(),
        clearcoat: o.clearcoat.unwrap_or_default().to_bits(),
        translucency: o.translucency.unwrap_or_default().to_bits(),
        pattern_scale: o.pattern_scale.unwrap_or_default().to_bits(),
        pattern_strength: o.pattern_strength.unwrap_or_default().to_bits(),
        emissive_r,
        emissive_g,
        emissive_b,
    }
}

pub(crate) const fn from_over(v: k::G3Override) -> Override {
    const fn opt(mask: u32, bit: u32, x: u32) -> Option<f32> {
        if mask & bit != 0 {
            Some(f(x))
        } else {
            None
        }
    }
    Override {
        base: if v.mask & 1 != 0 {
            Some([f(v.base_r), f(v.base_g), f(v.base_b), f(v.base_a)])
        } else {
            None
        },
        metallic: opt(v.mask, 2, v.metallic),
        roughness: opt(v.mask, 4, v.roughness),
        clearcoat: opt(v.mask, 8, v.clearcoat),
        translucency: opt(v.mask, 16, v.translucency),
        pattern_scale: opt(v.mask, 32, v.pattern_scale),
        pattern_strength: opt(v.mask, 64, v.pattern_strength),
        emissive: if v.mask & 128 != 0 {
            Some([f(v.emissive_r), f(v.emissive_g), f(v.emissive_b)])
        } else {
            None
        },
    }
}
impl Default for Override {
    fn default() -> Self {
        from_over(k::g3_override_default().unwrap())
    }
}
impl Default for Fog {
    fn default() -> Self {
        let v = k::g3_fog_default().unwrap();
        Self {
            base: f(v.base),
            density: f(v.density),
            falloff: f(v.falloff),
        }
    }
}

pub(crate) fn solid(v: Solid) -> k::G3Solid {
    let o = over(v.over);
    k::G3Solid {
        shape: v.shape.0,
        material: v.material.0,
        mask: o.mask,
        base_r: o.base_r,
        base_g: o.base_g,
        base_b: o.base_b,
        base_a: o.base_a,
        metallic: o.metallic,
        roughness: o.roughness,
        clearcoat: o.clearcoat,
        translucency: o.translucency,
        pattern_scale: o.pattern_scale,
        pattern_strength: o.pattern_strength,
        emissive_r: o.emissive_r,
        emissive_g: o.emissive_g,
        emissive_b: o.emissive_b,
    }
}
pub(crate) fn from_solid(v: k::G3Solid) -> Solid {
    Solid {
        shape: ShapeId(v.shape),
        material: MaterialId(v.material),
        over: from_over(k::G3Override {
            mask: v.mask,
            base_r: v.base_r,
            base_g: v.base_g,
            base_b: v.base_b,
            base_a: v.base_a,
            metallic: v.metallic,
            roughness: v.roughness,
            clearcoat: v.clearcoat,
            translucency: v.translucency,
            pattern_scale: v.pattern_scale,
            pattern_strength: v.pattern_strength,
            emissive_r: v.emissive_r,
            emissive_g: v.emissive_g,
            emissive_b: v.emissive_b,
        }),
    }
}

pub(crate) fn sun(v: &Sun) -> k::G3Sun {
    let [red, green, blue] = v.colour.map(f32::to_bits);
    k::G3Sun {
        dx: v.direction.x.to_bits(),
        dy: v.direction.y.to_bits(),
        dz: v.direction.z.to_bits(),
        red,
        green,
        blue,
        illuminance: v.illuminance.to_bits(),
        shadows: v.shadows.into(),
    }
}
pub(crate) fn from_sun(v: k::G3Sun) -> Sun {
    Sun {
        direction: Vec3::new(f(v.dx), f(v.dy), f(v.dz)),
        colour: [v.red, v.green, v.blue].map(f),
        illuminance: f(v.illuminance),
        shadows: v.shadows != 0,
    }
}
pub(crate) fn fill(v: &Fill) -> k::G3Fill {
    let [red, green, blue] = v.colour.map(f32::to_bits);
    k::G3Fill {
        dx: v.direction.x.to_bits(),
        dy: v.direction.y.to_bits(),
        dz: v.direction.z.to_bits(),
        red,
        green,
        blue,
        illuminance: v.illuminance.to_bits(),
    }
}
pub(crate) fn from_fill(v: k::G3Fill) -> Fill {
    Fill {
        direction: Vec3::new(f(v.dx), f(v.dy), f(v.dz)),
        colour: [v.red, v.green, v.blue].map(f),
        illuminance: f(v.illuminance),
    }
}
pub(crate) fn shadows(v: Shadows) -> k::G3Shadows {
    k::G3Shadows {
        cascades: v.cascades,
        size: v.size,
        distance: v.distance.to_bits(),
        quality: v.quality as u32,
        filter_radius: v.filter_radius.to_bits(),
    }
}
pub(crate) fn from_shadows(v: k::G3Shadows) -> Shadows {
    Shadows {
        cascades: v.cascades,
        size: v.size,
        distance: f(v.distance),
        quality: [ShadowQuality::Standard, ShadowQuality::High][v.quality as usize],
        filter_radius: f(v.filter_radius),
    }
}
pub(crate) fn environment(v: &Environment) -> k::G3Environment {
    let [zenith_r, zenith_g, zenith_b] = v.zenith.map(f32::to_bits);
    let [horizon_r, horizon_g, horizon_b] = v.horizon.map(f32::to_bits);
    let [ground_r, ground_g, ground_b] = v.ground.map(f32::to_bits);
    k::G3Environment {
        zenith_r,
        zenith_g,
        zenith_b,
        horizon_r,
        horizon_g,
        horizon_b,
        ground_r,
        ground_g,
        ground_b,
        sun_disc: v.sun_disc.to_bits(),
        ambient: v.ambient.to_bits(),
        density: v.fog.density.to_bits(),
        falloff: v.fog.falloff.to_bits(),
        base: v.fog.base.to_bits(),
    }
}
pub(crate) fn from_environment(v: k::G3Environment) -> Environment {
    Environment {
        zenith: [v.zenith_r, v.zenith_g, v.zenith_b].map(f),
        horizon: [v.horizon_r, v.horizon_g, v.horizon_b].map(f),
        ground: [v.ground_r, v.ground_g, v.ground_b].map(f),
        sun_disc: f(v.sun_disc),
        ambient: f(v.ambient),
        fog: Fog {
            base: f(v.base),
            density: f(v.density),
            falloff: f(v.falloff),
        },
    }
}

impl Default for ShadowQuality {
    fn default() -> Self {
        [Self::Standard, Self::High][k::g3_shadow_quality_default().unwrap() as usize]
    }
}
