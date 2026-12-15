fn event(e: &GestureEvent) -> [u64; 12] {
    let mut a = [0; 12];
    a[..4].copy_from_slice(&[
        e.gesture_id.0 as u64,
        e.node,
        e.kind as u64,
        e.time_s.to_bits(),
    ]);
    use GesturePayload::*;
    let (tag, x, y, v, w, vx, vy, n) = match e.payload {
        Tap { x, y, taps } => (0, x, y, taps as f64, 0., 0., 0., 0),
        LongPress {
            x,
            y,
            duration_s: d,
        } => (1, x, y, d, 0., 0., 0., 0),
        Pan {
            x,
            y,
            translation: t,
            velocity: v,
            pointers: n,
        } => (2, x, y, t[0], t[1], v[0], v[1], n),
        Pinch {
            focal: f,
            scale: v,
            scale_velocity: w,
        } => (3, f[0], f[1], v, w, 0., 0., 0),
        Rotate {
            focal: f,
            rotation_rad: v,
            angular_velocity_rad_s: w,
        } => (4, f[0], f[1], v, w, 0., 0., 0),
    };
    a[4] = tag;
    a[5..11].copy_from_slice(&[x, y, v, w, vx, vy].map(f64::to_bits));
    a[11] = n as u64;
    a
}
fn rt_value(v: Value) -> [u64; 5] {
    [
        v.x.to_bits(),
        v.y.to_bits(),
        v.z.to_bits(),
        v.w.to_bits(),
        v.oklab as u64,
    ]
}
fn profile(f: PlatformFeel) -> [f64; 5] {
    [
        f.slop,
        f.deceleration_tau_s,
        f.spring.stiffness,
        f.spring.damping,
        f.spring.mass,
    ]
}
fn feedback(
    e: &Engine,
    node: u64,
    p: Property,
    time: f64,
    tokens: [Option<HoldToken>; 3],
) -> [u64; 36] {
    let mut z = [0; 36];
    z[0] = e.now().to_bits();
    for (i, prop) in [p, Property::Scale, Property::Rotate]
        .into_iter()
        .enumerate()
    {
        z[1 + i] = e.value(node, prop).is_some() as u64;
    }
    if let Some(v) = e.target(node, p) {
        z[4] = 1;
        z[5..10].copy_from_slice(&rt_value(v));
    }
    for (i, t) in tokens.into_iter().enumerate() {
        if let Some(t) = t {
            z[10 + i] = e.has_hold(t) as u64;
            if let Some(v) = e.hold_velocity(t, time) {
                if i == 0 {
                    z[13] = v.x.to_bits();
                    z[14] = v.y.to_bits();
                } else {
                    z[14 + i] = v.x.to_bits();
                }
            }
        }
    }
    z
}
