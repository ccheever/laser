use super::*;
pub const fn fields(e: Effect) -> [u32; 32] {
    let (present, first, len) = match e.picture {
        None => (0, 0, 0),
        Some((a, b)) => (1, a, b),
    };
    [
        e.count,
        e.rate.to_bits(),
        e.shape.kind,
        e.shape.extents[0].to_bits(),
        e.shape.extents[1].to_bits(),
        e.shape.extents[2].to_bits(),
        e.life.to_bits(),
        e.jitter.to_bits(),
        e.speed[0].to_bits(),
        e.speed[1].to_bits(),
        e.spread.to_bits(),
        e.gravity[0].to_bits(),
        e.gravity[1].to_bits(),
        e.gravity[2].to_bits(),
        e.drag.to_bits(),
        e.size[0].to_bits(),
        e.size[1].to_bits(),
        e.size_curve as u32,
        u32::from_le_bytes(e.colour[0]),
        u32::from_le_bytes(e.colour[1]),
        e.colour_curve as u32,
        e.spin.to_bits(),
        e.stretch.to_bits(),
        present,
        first,
        len,
        e.additive as u32,
        e.world as u32,
        0,
        0,
        0,
        0,
    ]
}
pub const fn raw(d: Definition) -> [u32; 32] {
    match d {
        Definition::Particle(e) => fields(e),
        Definition::Trail(t) => {
            let mut r = fields(t.style);
            r[28] = 1;
            r[29] = t.points;
            r[30] = t.spacing.to_bits();
            r[31] = t.repeat as u32;
            r
        }
        Definition::Framed(e, f) => {
            let mut r = fields(e);
            r[28] = 2;
            // Keep an overlong nonempty span distinct from an empty run.
            // fx_run_valid rejects it before any frames are read.
            r[25] = if f.len() <= u32::MAX as usize {
                f.len() as u32
            } else {
                u32::MAX
            };
            r
        }
    }
}
pub const fn metadata(c: &Compiled) -> [u32; 7] {
    [
        c.q,
        c.m,
        c.slots,
        c.period,
        c.hz,
        c.longest,
        c.drawn_rate.to_bits(),
    ]
}
use exact_game_core::{
    math::{Pose, Quat, Vec3},
    Owner,
};
pub fn owner(o: &Owner) -> (u32, u32, &[u8]) {
    match o {
        Owner::Entity(e) => (e.index, e.generation, &[]),
        Owner::Instance { scope, key } => (scope.0, scope.1, key),
    }
}
pub fn pose(p: Pose) -> [u32; 10] {
    let (t, q, s) = (p.translation, p.rotation, p.scale);
    [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(f32::to_bits)
}
pub fn vector(w: &[u32]) -> Vec3 {
    Vec3::new(
        f32::from_bits(w[0]),
        f32::from_bits(w[1]),
        f32::from_bits(w[2]),
    )
}
pub fn place(w: &[u32]) -> Pose {
    let f = f32::from_bits;
    Pose {
        translation: vector(w),
        rotation: Quat {
            x: f(w[3]),
            y: f(w[4]),
            z: f(w[5]),
            w: f(w[6]),
        },
        scale: vector(&w[7..]),
    }
}
pub const fn generation(g: &Generation, ring: Option<(u32, u32)>) -> [u32; 19] {
    let (end, present) = match g.until {
        Some(t) => (t.0, 1),
        None => (0, 0),
    };
    let (seed, fixed) = match g.seed {
        Some(n) => (n, 1),
        None => (0, 0),
    };
    let (base, len) = match ring {
        Some(v) => v,
        None => (0, 0),
    };
    [
        g.effect.0,
        g.burst as u32,
        g.since.0 as u32,
        (g.since.0 >> 32) as u32,
        g.phase as u32,
        end as u32,
        (end >> 32) as u32,
        present,
        seed,
        g.density.to_bits(),
        g.extent.to_bits(),
        g.scale.to_bits(),
        u32::from_le_bytes(g.tint),
        g.layer as u32,
        g.key as u32,
        g.order_y as u32,
        base,
        len,
        fixed,
    ]
}
pub const fn pair(w: &[u32], i: usize) -> u64 {
    w[i] as u64 | ((w[i + 1] as u64) << 32)
}
pub const fn unpack(w: [u32; 19]) -> Generation {
    Generation {
        effect: Id(w[0]),
        burst: w[1] != 0,
        since: Tick(pair(&w, 2)),
        phase: w[4] as u8,
        until: if w[7] == 0 {
            None
        } else {
            Some(Tick(pair(&w, 5)))
        },
        seed: if w[18] == 0 { None } else { Some(w[8]) },
        density: f32::from_bits(w[9]),
        extent: f32::from_bits(w[10]),
        scale: f32::from_bits(w[11]),
        tint: w[12].to_le_bytes(),
        layer: w[13] as i32,
        key: w[14] as i32,
        order_y: w[15] != 0,
    }
}
