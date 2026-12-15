use exact_motion::{gesture::*, Value};

pub fn rows(events: &[GestureProgramEvent]) -> Vec<u64> {
    let mut dst = Vec::new();
    for ev in events {
        use GestureCommitKind::*;
        let mut r = [0u64; 12];
        match ev {
            GestureProgramEvent::Lifecycle {
                program_id,
                node,
                property,
                kind,
                committed_target,
                committed,
                velocity,
            } => {
                let t = committed_target.unwrap_or(Value::ZERO);
                r[10] = t.z.to_bits();
                r[11] = t.w.to_bits();
                r[..10].copy_from_slice(&[
                    0,
                    program_id.0 as _,
                    *node,
                    *property as _,
                    *kind as _,
                    committed_target.is_some() as u64 + 2 * (*committed as u64),
                    t.x.to_bits(),
                    t.y.to_bits(),
                    velocity[0].to_bits(),
                    velocity[1].to_bits(),
                ]);
            }
            GestureProgramEvent::Present {
                program_id,
                node,
                property,
                value,
            } => {
                r[..8].copy_from_slice(&[
                    1,
                    program_id.0 as _,
                    *node,
                    *property as _,
                    0,
                    0,
                    value.x.to_bits(),
                    value.y.to_bits(),
                ]);
                r[8] = value.z.to_bits();
                r[9] = value.w.to_bits();
            }
            GestureProgramEvent::Haptic(c) => {
                r[0] = 2;
                r[2] = c.node;
                r[4] = c.kind as _;
            }
            GestureProgramEvent::Commit(c) => {
                r[0] = 3;
                r[2] = c.node;
                let (tag, v): (u64, &[f64]) = match c.kind {
                    SwipeRight => (0, &[]),
                    SwipeLeft => (1, &[]),
                    DetentRelease { target, velocity } => (2, &[target, velocity]),
                    HeightRelease { height, velocity } => (3, &[height, velocity]),
                    TransformRelease {
                        x,
                        y,
                        scale,
                        vx,
                        vy,
                        vscale,
                    } => (4, &[x, y, scale, vx, vy, vscale]),
                    DoubleTap => (5, &[]),
                    LongPress => (6, &[]),
                    PanRelease { vx, vy } => (7, &[vx, vy]),
                    ReorderDrop(_) => (8, &[]),
                };
                r[4] = tag;
                for (d, x) in r[6..].iter_mut().zip(v) {
                    *d = x.to_bits()
                }
            }
        }
        dst.extend(r);
    }
    dst
}
