// Projection of Motion's K animation_parse frame, value and curve cells.
use crate::k;
use exact_motion::{
    Easing, Keyframes, LinearStop, Property, StepPosition, Value, animation::Keyframe,
};

// Motion stores counts and offsets in the same numeric cells as values.
fn count(cell: f64) -> usize {
    assert!(cell.fract() == 0. && (0.0..=f64::from(u32::MAX)).contains(&cell));
    cell as usize
}
fn curve(row: &[f64]) -> Easing {
    use Easing::*;
    match row[0] as u32 {
        0 => Linear,
        1 => Ease,
        2 => EaseIn,
        3 => EaseOut,
        4 => EaseInOut,
        5 => CubicBezier {
            x1: row[3],
            y1: row[4],
            x2: row[5],
            y2: row[6],
        },
        6 => Steps {
            count: count(row[1]).try_into().unwrap(),
            position: StepPosition::ALL[row[2] as usize],
        },
        7 => PiecewiseLinear(
            row[8..8 + 2 * count(row[7])]
                .chunks_exact(2)
                .map(|pair| LinearStop {
                    input: pair[0],
                    output: pair[1],
                })
                .collect(),
        ),
        _ => unreachable!(),
    }
}
fn entries(values: &[f64]) -> Vec<(Property, Value)> {
    values
        .chunks_exact(6)
        .map(|row| {
            let p = match row[0] as usize {
                27 => Property::Layout,
                28 => Property::D,
                n => Property::ALL[n],
            };
            (
                p,
                Value {
                    x: row[1],
                    y: row[2],
                    z: row[3],
                    w: row[4],
                    oklab: row[5] != 0.,
                },
            )
        })
        .collect()
}
pub fn parse(text: &str) -> Option<Keyframes> {
    let mut frames = [0.; 160];
    let mut values = vec![0.; 13056];
    let mut curves = vec![0.; 11 + 2 * text.len()];
    let mut meta = [0; 9];
    let code = k::kh_parse_frames(
        text.as_bytes(),
        0,
        &mut frames,
        &mut values,
        &mut curves,
        &mut meta,
    )
    .unwrap();
    if code != 0 {
        return None;
    }
    let rows = frames[..5 * meta[7] as usize]
        .chunks_exact(5)
        .map(|row| {
            let at = row[1] as usize;
            let first = row[2] as usize;
            let dark = first + 6 * count(row[3]);
            Keyframe {
                offset: row[0],
                easing: (at != 0).then(|| curve(&curves[at..])),
                values: entries(&values[first..dark]),
                dark: entries(&values[dark..dark + 6 * count(row[4])]),
            }
        })
        .collect();
    Some(Keyframes(rows))
}
