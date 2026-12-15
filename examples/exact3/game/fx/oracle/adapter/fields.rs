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
            r[25] = f.len() as u32;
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
