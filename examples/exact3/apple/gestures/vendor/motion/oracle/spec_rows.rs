fn spec_row(s: &GestureSpec) -> [f64; 9] {
    let mut r = [0.; 9];
    match *s {
        GestureSpec::Tap {
            max_slop,
            max_duration_s,
            required_taps,
            max_tap_gap_s,
            max_tap_distance,
        } => {
            r[1..6].copy_from_slice(&[
                max_slop,
                max_duration_s,
                required_taps as f64,
                max_tap_gap_s,
                max_tap_distance,
            ]);
        }
        GestureSpec::LongPress {
            min_duration_s,
            max_slop,
        } => {
            r[..3].copy_from_slice(&[1., min_duration_s, max_slop]);
        }
        GestureSpec::Pan {
            axes,
            min_distance,
            min_pointers,
            max_pointers,
            lock_angle_rad,
            edge_yield,
        } => {
            r[..6].copy_from_slice(&[
                2.,
                axes as u8 as f64,
                min_distance,
                min_pointers as f64,
                max_pointers as f64,
                lock_angle_rad,
            ]);
            match edge_yield {
                EdgeYield::None => (),
                EdgeYield::Leading { inset } => {
                    r[6] = 1.;
                    r[7] = inset;
                }
                EdgeYield::BothEdges {
                    leading_inset,
                    trailing_inset,
                } => {
                    r[6] = 2.;
                    r[7] = leading_inset;
                    r[8] = trailing_inset;
                }
            }
        }
        GestureSpec::Pinch { min_scale_delta } => {
            r[0] = 3.;
            r[1] = min_scale_delta;
        }
        GestureSpec::Rotate { min_angle_rad } => {
            r[0] = 4.;
            r[1] = min_angle_rad;
        }
    }
    r
}
fn unpack_spec(r: &[f64]) -> GestureSpec {
    match r[0] as u32 {
        0 => GestureSpec::Tap {
            max_slop: r[1],
            max_duration_s: r[2],
            required_taps: r[3] as u8,
            max_tap_gap_s: r[4],
            max_tap_distance: r[5],
        },
        1 => GestureSpec::LongPress {
            min_duration_s: r[1],
            max_slop: r[2],
        },
        2 => GestureSpec::Pan {
            axes: [PanAxes::Horizontal, PanAxes::Vertical, PanAxes::Any][r[1] as usize],
            min_distance: r[2],
            min_pointers: r[3] as u8,
            max_pointers: r[4] as u8,
            lock_angle_rad: r[5],
            edge_yield: match r[6] as u32 {
                0 => EdgeYield::None,
                1 => EdgeYield::Leading { inset: r[7] },
                2 => EdgeYield::BothEdges {
                    leading_inset: r[7],
                    trailing_inset: r[8],
                },
                _ => unreachable!(),
            },
        },
        3 => GestureSpec::Pinch {
            min_scale_delta: r[1],
        },
        4 => GestureSpec::Rotate {
            min_angle_rad: r[1],
        },
        _ => unreachable!(),
    }
}
