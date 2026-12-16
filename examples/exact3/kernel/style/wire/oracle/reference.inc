use exact_kernel_style::{
    style::{self, IntrinsicSize},
    wire::codec::{align8, Reader, Writer},
    *,
};
use exact_motion::{
    Direction, FillMode, Property, StepPosition, MAX_ANIMATIONS, MAX_KEYFRAMES, MAX_TRANSITIONS,
    MAX_VALUES,
};
const NO: u32 = u32::MAX;
fn f(n: f32) -> u64 {
    n.to_bits() as u64
}
fn scalar(bits: u64) -> f32 {
    f32::from_bits(bits as u32)
}
fn dim(d: &Dimension) -> (u32, [u64; 4], &'static str) {
    use Dimension::*;
    let (mut a, mut b, mut c, mut name) = (0, 0, 0, "");
    let t = match *d {
        Auto => 0,
        Points(n) => {
            a = f(n);
            1
        }
        Percent(n) => {
            a = f(n);
            2
        }
        Env(e, n) => {
            a = f(n);
            3 + e as u32
        }
        Calc(n, m) => {
            a = f(n);
            b = f(m);
            7
        }
        Segment(v, x, y, n) => {
            a = f(n);
            b = x as u64;
            c = y as u64;
            name = v.name();
            8 + v as u32
        }
        Viewport(v, n) => {
            a = f(n);
            name = v.name();
            14 + v as u32
        }
        Compare(_) => 24,
        Region(r, e, n) => {
            a = f(n);
            b = r as u64;
            c = e as u64;
            name = r.prefix();
            25
        }
        Intrinsic(size) => 26 + size as u32,
    };
    (t, [a, b, c, 0], name)
}
fn color_fields(v: ColorValue, w: &mut [u64; 7]) {
    match v {
        ColorValue::Fixed(c) => {
            w[2] = 0;
            w[3] = c.0 as u64
        }
        ColorValue::LightDark(c, d) => {
            w[2] = 1;
            w[3] = c.0 as u64;
            w[4] = d.0 as u64
        }
        ColorValue::Role(i) => {
            w[2] = 2;
            w[3] = i as u64
        }
        ColorValue::Moving(c, a) => {
            w[2] = 5;
            for i in 0..3 {
                w[3 + i] = c[i] as u16 as u64
            }
            w[6] = a as u64
        }
        _ => unreachable!(),
    }
}
fn read(op: u32, id: u32, auto: bool, s: &[u8]) -> (u32, [u64; 7], Vec<u8>) {
    let row = StyleId::from_bit(id).unwrap();
    let mut r = Reader::new(s);
    let mut w = [0; 7];
    let mut out = Writer::new();
    let result = (|| -> Result<(), DecodeError> {
        match op {
            0 => {
                let n = r.u8()?;
                w[3] = n as u64;
                out.u8(n)
            }
            1 => {
                let n = r.u16()?;
                w[3] = n as u64;
                out.u16(n)
            }
            2 => {
                let n = r.u32()?;
                w[3] = n as u64;
                out.u32(n)
            }
            3 => {
                let n = r.u64()?;
                w[3] = n;
                out.u64(n)
            }
            4 => {
                let h = r.line_height()?;
                out.line_height(h);
                match h {
                    LineHeight::Normal => {}
                    LineHeight::Number(v) => {
                        w[2] = 1;
                        w[3] = f(v)
                    }
                    LineHeight::Length(v) => {
                        w[2] = 2;
                        w[3] = f(v)
                    }
                }
            }
            5 => {
                let d = r.dimension(row, auto)?;
                let (t, args, _) = dim(&d);
                w[2] = t as u64;
                w[3..].copy_from_slice(&args);
                out.dimension(d)
            }
            6 => {
                let v = r.auto_i32()?;
                if let Some(n) = v {
                    w[2] = 1;
                    w[3] = n as u32 as u64
                }
                out.auto_i32(v)
            }
            7 => {
                let v = r.vec2()?;
                w[3] = f(v.x);
                w[4] = f(v.y);
                out.vec2(v)
            }
            8 => {
                let m = r.style_mask()?;
                w[3..].copy_from_slice(&m.words);
                out.style_mask(m)
            }
            9 => {
                let t = r.string()?;
                w[3] = 4;
                w[4] = t.len() as u64;
                out.string(t)
            }
            10 | 11 => {
                let v = if op == 10 {
                    Some(r.color_value()?)
                } else {
                    r.optional_color()?
                };
                if let Some(c) = v {
                    color_fields(c, &mut w)
                } else {
                    w[2] = 256
                }
                if op == 10 {
                    out.color_value(v.unwrap())
                } else {
                    out.optional_color(v)
                }
            }
            _ => unreachable!(),
        }
        Ok(())
    })();
    w[0] = r.position() as u64;
    use DecodeError::*;
    let status = match result {
        Ok(()) => 0,
        Err(Truncated { needed, available }) => {
            assert_eq!(available, r.remaining());
            w[1] = needed as u64;
            1
        }
        Err(StringTooLong(n)) => {
            w[1] = n as u64;
            2
        }
        Err(InvalidUtf8) => 3,
        Err(InvalidLineHeight) => 4,
        Err(AutoNotAdmitted { style }) => {
            assert_eq!(row, style);
            5
        }
        Err(UnknownDimensionKind(n)) => {
            w[2] = n as u64;
            6
        }
        Err(NonFinite(style)) => {
            assert_eq!(row, style);
            7
        }
        Err(InvalidComparison) => 8,
        Err(BadAutoI32(n)) => {
            w[2] = n as u64;
            9
        }
        Err(BadColorValue(n)) => {
            w[2] = n as u64;
            10
        }
        Err(e) => panic!("{op} {s:?} {e:?}"),
    };
    (status, w, out.into_vec())
}
fn field(k: u32, v: u8) -> u32 {
    let n = v as u32;
    match k {
        0 if n <= MAX_ANIMATIONS as u32 => n,
        1 => Direction::from_wire(v).map_or(NO, |d| d as u32),
        2 => FillMode::from_wire(v).map_or(NO, |d| d as u32),
        3 if n <= MAX_KEYFRAMES as u32 => n,
        4 if n <= MAX_VALUES as u32 => n,
        5 => Property::from_wire(v).map_or(NO, |p| p.components() as u32 + 8 * p.is_color() as u32),
        6 if n < 2 => n,
        7 if n <= MAX_TRANSITIONS as u32 => n,
        8 => match n {
            0 => 29,
            p if p == Property::COUNT as u32 + 1 => 30,
            p if p == Property::D as u32 + 1 => Property::D as u32,
            _ => Property::from_wire(v - 1)
                .filter(|p| *p != Property::ShadowColor)
                .map_or(NO, |p| p as u32),
        },
        9 => StepPosition::from_wire(v).map_or(NO, |s| s as u32),
        10 if n <= exact_motion::easing::MAX_LINEAR_STOPS as u32 => n,
        11 if n <= 8 => n,
        12 => (v != 0) as u32,
        _ => NO,
    }
}

fn sequence(mode: u32, s: &[u8]) -> (u32, u64, u64, Vec<u8>) {
    use DecodeError::*;
    let mut r = Reader::new(s);
    let mut out = Writer::new();
    let v = match mode {
        0 => r.transitions().map(|t| out.transitions(&t)),
        1 => r.animations().map(|a| out.animations(&a)),
        2 => style::ks_timing_probe(&mut r, &mut out),
        _ => unreachable!(),
    };
    let (code, n) = match v {
        Ok(()) => (0, 0),
        Err(InvalidAnimation(e)) => (21, animation_code(e)),
        Err(InvalidTransition(e)) => (20, transition_code(e)),
        Err(Truncated { needed, available }) => {
            assert_eq!(r.remaining(), available);
            (1, needed as u64)
        }
        Err(StringTooLong(n)) => (2, n as u64),
        Err(InvalidUtf8) => (3, 0),
        Err(BadAnimation) => (13, 0),
        Err(TooManyTransitions(n)) => (14, n as u64),
        Err(UnknownTransitionProperty(n)) => (15, n as u64),
        Err(UnknownEasing(n)) => (16, n as u64),
        Err(UnknownStepPosition(n)) => (17, n as u64),
        Err(TooManyEasingStops(n)) => (18, n as u64),
        Err(e) => panic!("{e:?} {s:?}"),
    };
    (code, r.position() as u64, n, out.into_vec())
}

fn motion_bytes(mode: u32, prop: u8, timing: &[u8], tail: &[u8]) -> Vec<u8> {
    let mut b = vec![1];
    if mode == 1 {
        b.extend([2, 0, 0, 0, 97, 98])
    } else {
        b.push(prop)
    }
    for v in [1f32, -0.25] {
        b.extend(v.to_le_bytes())
    }
    b.extend(timing);
    if mode == 1 {
        b.extend(1f32.to_le_bytes());
        b.extend(tail)
    }
    b
}

fn easing_code(e: exact_motion::EasingError) -> u64 {
    use exact_motion::EasingError::*;
    match e {
        NonFinite => 1,
        ControlPointOutOfRange => 2,
        ZeroSteps => 3,
        JumpNoneNeedsTwoSteps => 4,
        TooFewStops => 5,
        StopsNotSorted => 6,
        StopOutOfRange => 7,
        TooManyStops => 8,
    }
}
fn animation_code(e: exact_motion::AnimationError) -> u64 {
    use exact_motion::AnimationError::*;
    match e {
        TooMany => 1,
        TooManyKeyframes => 2,
        TooManyValues => 3,
        NegativeDuration => 6,
        NegativeCount => 7,
        OffsetOutOfRange => 8,
        Unordered => 9,
        ValueShape => 10,
        HalfShadow => 12,
        AxesDiffer => 14,
        Endless => 15,
        NonFinite("duration") => 20,
        NonFinite("delay") => 21,
        NonFinite("iteration count") => 22,
        NonFinite("keyframe offset") => 23,
        NonFinite("keyframe value") => 24,
        NonFinite(s) => panic!("{s}"),
        Repeated(p) => 30 + p as u64,
        DarkWithoutLight(p) => 60 + p as u64,
        Easing(e) => 100 + easing_code(e),
    }
}
fn transition_code(e: exact_motion::TransitionError) -> u64 {
    use exact_motion::{SpringError as S, TransitionError::*};
    match e {
        TooMany => 1,
        NonFinite("duration") => 2,
        NonFinite("delay") => 3,
        NonFinite(s) => panic!("{s}"),
        NegativeDuration => 4,
        SpringDeclaresDuration => 5,
        SpringNegativeDelay => 6,
        Easing(e) => 10 + easing_code(e),
        Spring(e) => {
            20 + match e {
                S::NonFinite("stiffness") => 1,
                S::NonFinite("damping") => 2,
                S::NonFinite("mass") => 3,
                S::NonFinite(s) => panic!("{s}"),
                S::NonPositiveStiffness => 4,
                S::NegativeDamping => 5,
                S::NonPositiveMass => 6,
                S::OutOfRange => 7,
            }
        }
    }
}
