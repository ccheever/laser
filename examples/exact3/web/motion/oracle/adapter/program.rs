use super::*;

// Preserve enum discriminants and the original counts, including counts over
// the wire capacity. The K reader validates the counts before accessing data.
pub fn pack(p: &GestureProgram) -> [u64; 160] {
    let mut a = [0; 160];
    a[0] = 30;
    a[1] = p.node();
    let spring = match p {
        GestureProgram::Single(p) => {
            a[3] = 10;
            a[4] = p.property as _;
            a[5] = p.channel as _;
            a[6] = p.input_scale.to_bits();
            a[7] = p.scroll as _;
            match p.bounds {
                TransferBounds::Unbounded => (),
                TransferBounds::Clamp { min, max } => {
                    a[8..11].copy_from_slice(&[1, min.to_bits(), max.to_bits()]);
                }
                TransferBounds::RubberBand {
                    min,
                    max,
                    resistance,
                    hard_min,
                    hard_max,
                } => {
                    a[8..16].copy_from_slice(&[
                        2,
                        min.to_bits(),
                        max.to_bits(),
                        resistance.to_bits(),
                        hard_min.is_some() as _,
                        hard_min.unwrap_or_default().to_bits(),
                        hard_max.is_some() as _,
                        hard_max.unwrap_or_default().to_bits(),
                    ]);
                }
            }
            match &p.release {
                ReleaseRule::ReturnToRest => (),
                ReleaseRule::SnapDetents {
                    detents,
                    projection_tau_s,
                } => {
                    a[16] = 1;
                    a[17] = projection_tau_s.to_bits();
                    a[24] = u64::try_from(detents.len()).unwrap();
                    for (dst, x) in a[25..41].iter_mut().zip(detents) {
                        *dst = x.to_bits()
                    }
                }
                ReleaseRule::CommitThreshold {
                    direction,
                    threshold,
                    projection_tau_s,
                    committed_target,
                    rest_target,
                } => {
                    a[16..24].copy_from_slice(&[
                        2,
                        projection_tau_s.to_bits(),
                        threshold.to_bits(),
                        *direction as _,
                        committed_target.is_some() as _,
                        committed_target.unwrap_or_default().to_bits(),
                        rest_target.is_some() as _,
                        rest_target.unwrap_or_default().to_bits(),
                    ]);
                }
            }
            if let Some(v) = p.initial_value {
                a[45] = 1;
                a[46..50].copy_from_slice(&bits(v));
            }
            a[50] = u64::try_from(p.haptics.len()).unwrap();
            for (dst, cue) in a[51..115].chunks_exact_mut(4).zip(&p.haptics) {
                dst.copy_from_slice(&[
                    cue.value.to_bits(),
                    cue.kind as _,
                    cue.hysteresis.to_bits(),
                    cue.direction as _,
                ]);
            }
            a[115] = u64::try_from(p.companions.len()).unwrap();
            for (dst, c) in a[116..144].chunks_exact_mut(7).zip(&p.companions) {
                let m = &c.map;
                dst.copy_from_slice(&[
                    c.node,
                    c.property as _,
                    m.in_min.to_bits(),
                    m.in_max.to_bits(),
                    m.out_min.to_bits(),
                    m.out_max.to_bits(),
                    m.clamp as _,
                ]);
            }
            p.spring
        }
        GestureProgram::TransformPair(p) => {
            a[3] = 11;
            a[7] = p.scroll as _;
            a[144..149].copy_from_slice(&[
                p.center[0].to_bits(),
                p.center[1].to_bits(),
                p.min_scale.to_bits(),
                p.max_scale.to_bits(),
                p.scale_resistance.to_bits(),
            ]);
            if let Some(bounds) = p.pan_bounds {
                a[149] = 1;
                a[150..154].copy_from_slice(&bounds.map(f64::to_bits));
            }
            p.spring
        }
    };
    if let Some(c) = spring {
        a[41..45].copy_from_slice(&[
            1,
            c.stiffness.to_bits(),
            c.damping.to_bits(),
            c.mass.to_bits(),
        ]);
    }
    a
}
