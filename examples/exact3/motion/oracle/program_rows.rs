// A fixed header and separately borrowed tails. Nodes use two exact u32 limbs.
fn bound_row(b: TransferBounds) -> [f64; 8] {
    match b {
        TransferBounds::Unbounded => [0.; 8],
        TransferBounds::Clamp { min, max } => [1., min, max, 0., 0., 0., 0., 0.],
        TransferBounds::RubberBand {
            min,
            max,
            resistance,
            hard_min,
            hard_max,
        } => [
            2.,
            min,
            max,
            resistance,
            hard_min.is_some() as u8 as f64,
            hard_min.unwrap_or_default(),
            hard_max.is_some() as u8 as f64,
            hard_max.unwrap_or_default(),
        ],
    }
}
fn map_row(m: RangeMap) -> [f64; 5] {
    [
        m.in_min,
        m.in_max,
        m.out_min,
        m.out_max,
        m.clamp as u8 as f64,
    ]
}
fn program_rows(p: &GestureProgram) -> ([f64; 38], &[f64], Vec<f64>, Vec<f64>) {
    let mut row = [0.; 38];
    let mut detents: &[f64] = &[];
    let mut h = Vec::new();
    let mut c = Vec::new();
    let (node, spring, scroll) = match p {
        GestureProgram::Single(s) => {
            row[1] = s.property as u32 as f64;
            row[2] = s.channel as u32 as f64;
            row[3] = s.input_scale;
            row[5..13].copy_from_slice(&bound_row(s.bounds));
            match &s.release {
                ReleaseRule::ReturnToRest => {}
                ReleaseRule::SnapDetents {
                    detents: d,
                    projection_tau_s: t,
                } => {
                    row[13] = 1.;
                    row[14] = *t;
                    detents = d;
                }
                ReleaseRule::CommitThreshold {
                    threshold,
                    direction,
                    projection_tau_s: t,
                    committed_target: a,
                    rest_target: b,
                } => {
                    row[13..21].copy_from_slice(&[
                        2.,
                        *t,
                        *threshold,
                        *direction as u32 as f64,
                        a.is_some() as u8 as f64,
                        a.unwrap_or_default(),
                        b.is_some() as u8 as f64,
                        b.unwrap_or_default(),
                    ]);
                }
            }
            if let Some(v) = s.initial_value {
                row[25..30].copy_from_slice(&[1., v.x, v.y, v.z, v.w]);
                row[37] = v.oklab as u8 as f64;
            }
            for t in &s.haptics {
                h.extend([
                    t.value,
                    t.kind as u32 as f64,
                    t.hysteresis,
                    t.direction as u32 as f64,
                ]);
            }
            for b in &s.companions {
                c.extend([
                    b.property as u32 as f64,
                    b.node as u32 as f64,
                    (b.node >> 32) as f64,
                ]);
                c.extend(map_row(b.map));
            }
            (s.node, s.spring, s.scroll)
        }
        GestureProgram::TransformPair(t) => {
            row[0] = 1.;
            row[1..3].copy_from_slice(&t.center);
            row[6..9].copy_from_slice(&[t.min_scale, t.max_scale, t.scale_resistance]);
            if let Some(b) = t.pan_bounds {
                row[30..34].copy_from_slice(&b);
                row[34] = 1.;
            }
            (t.node, t.spring, t.scroll)
        }
    };
    row[4] = scroll as u32 as f64;
    if let Some(s) = spring {
        row[21..25].copy_from_slice(&[1., s.stiffness, s.damping, s.mass]);
    }
    row[35] = node as u32 as f64;
    row[36] = (node >> 32) as f64;
    (row, detents, h, c)
}
