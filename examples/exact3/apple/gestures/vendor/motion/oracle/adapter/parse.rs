//! Rebuild Rust enums and borrowed slices from K's rows and source spans.
use crate::easing::{Easing, LinearStop, StepPosition};
use crate::spring::SpringConfig;
use crate::transition::TransitionError;
use crate::transition::{TimingFunction, Transition, TransitionProperty, Transitions};
use laser_motion as k;

// DECLARATIONS

fn message(code: u32, text: &str, fun: &str) -> String {
    let mut buf = vec![0; text.len() + fun.len() + 256];
    let w = k::motion_parse_error_fmt(code, text.as_bytes(), fun.as_bytes(), &mut buf).unwrap();
    assert_eq!(w.status, 0);
    buf.truncate(w.end as usize);
    String::from_utf8(buf).unwrap()
}
impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use ParseError::*;
        let msg = match self {
            Empty => message(1, "", ""),
            UnknownProperty(s) => message(2, s, ""),
            BadTime(s) => message(3, s, ""),
            BadEasing(s) => message(4, s, ""),
            BadShape(s) => message(5, s, ""),
            BadArguments { text, function } => message(6, text, function),
            Invalid(e) => message(7, &e.to_string(), ""),
            BadValue(s) => message(0, s, ""),
            InvalidAnimation(e) => message(8, &e.to_string(), ""),
            SpringInAnimation(s) => message(9, s, ""),
        };
        f.write_str(&msg)
    }
}
pub(crate) fn error(code: u32, s: &str) -> ParseError {
    use ParseError::*;
    match code {
        2 => UnknownProperty(s.into()),
        3 => BadTime(s.into()),
        4 => BadEasing(s.into()),
        10..=13 => BadArguments {
            text: s.into(),
            function: EASING_FUNCTIONS[(code - 10) as usize].0,
        },
        21..=26 => BadShape(message(code, s, "")),
        101..=127 => Invalid(crate::transition::decode_error(code - 100).unwrap_err()),
        _ => unreachable!("unexpected parse status {code}"),
    }
}
pub(crate) fn timing(r: &[f64]) -> TimingFunction {
    use Easing::*;
    TimingFunction::Easing(match r[3] as u32 {
        0 => Linear,
        1 => Ease,
        2 => EaseIn,
        3 => EaseOut,
        4 => EaseInOut,
        5 => CubicBezier {
            x1: r[6],
            y1: r[7],
            x2: r[8],
            y2: r[9],
        },
        6 => Steps {
            count: r[4] as u16,
            position: StepPosition::ALL[r[5] as usize],
        },
        7 => PiecewiseLinear(
            r[11..11 + 2 * r[10] as usize]
                .chunks_exact(2)
                .map(|pair| LinearStop {
                    input: pair[0],
                    output: pair[1],
                })
                .collect(),
        ),
        8 => {
            return TimingFunction::Spring(SpringConfig {
                stiffness: r[6],
                damping: r[7],
                mass: r[8],
            })
        }
        _ => unreachable!(),
    })
}
impl Transitions {
    /// Read a CSS shorthand declaration.
    pub fn parse(text: &str) -> Result<Self, ParseError> {
        let mut rows = vec![0.; 99 + 2 * text.len()];
        let mut meta = [0; 4];
        let code = k::motion_transitions_parse(text.as_bytes(), &mut rows, &mut meta).unwrap();
        if code != 0 {
            return Err(error(
                code,
                &text[meta[0] as usize..(meta[0] + meta[1]) as usize],
            ));
        }
        let mut view = &rows[..meta[3] as usize];
        let mut result = Vec::with_capacity(meta[2] as usize);
        for _ in 0..meta[2] {
            result.push(Transition {
                property: TransitionProperty::decode(view[0] as u32),
                duration: view[1],
                delay: view[2],
                timing: timing(view),
            });
            view = &view[11 + 2 * view[10] as usize..];
        }
        assert!(view.is_empty());
        Ok(Self(result))
    }
}
pub(crate) fn time(s: &str) -> Result<f64, ParseError> {
    let n = k::motion_parse_time(s.as_bytes()).unwrap();
    n.present
        .then_some(n.value)
        .ok_or_else(|| ParseError::BadTime(s.to_string()))
}
pub(crate) fn easing(s: &str) -> Result<TimingFunction, ParseError> {
    let mut row = vec![0.; 11 + 2 * s.len()];
    let code = k::motion_parse_easing(s.as_bytes(), &mut row).unwrap();
    if code != 0 {
        return Err(error(code, s));
    }
    Ok(timing(&row))
}
pub(crate) fn split_top_level(s: &str, sep: char) -> Vec<&str> {
    let mut spans = vec![0; 2 * (s.len() + 1)];
    let n = k::motion_parse_split_top_level(s.as_bytes(), sep as u32, &mut spans).unwrap();
    spans[..2 * n as usize]
        .chunks_exact(2)
        .map(|v| &s[v[0] as usize..v[1] as usize])
        .collect()
}
