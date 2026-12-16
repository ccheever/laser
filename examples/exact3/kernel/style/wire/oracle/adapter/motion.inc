use super::codec::{Reader, Writer};
use crate::DecodeError;
use exact_motion::{
    Animation, AnimationError as A, Animations, Direction, Easing, EasingError as E, FillMode,
    Keyframes, LinearStop, Property, SpringConfig, SpringError as S, StepPosition, TimingFunction,
    Transition, TransitionError as T, TransitionProperty, Transitions, Value, animation::Keyframe,
};

fn easing_error(code: u64) -> E {
    [
        E::NonFinite,
        E::ControlPointOutOfRange,
        E::ZeroSteps,
        E::JumpNoneNeedsTwoSteps,
        E::TooFewStops,
        E::StopsNotSorted,
        E::StopOutOfRange,
        E::TooManyStops,
    ][code as usize - 1]
}
pub(super) fn anim_error(code: u64) -> A {
    match code {
        1 => A::TooMany,
        2 => A::TooManyKeyframes,
        3 => A::TooManyValues,
        6 => A::NegativeDuration,
        7 => A::NegativeCount,
        8 => A::OffsetOutOfRange,
        9 => A::Unordered,
        10 => A::ValueShape,
        12 => A::HalfShadow,
        14 => A::AxesDiffer,
        15 => A::Endless,
        20..=24 => A::NonFinite(
            [
                "duration",
                "delay",
                "iteration count",
                "keyframe offset",
                "keyframe value",
            ][code as usize - 20],
        ),
        30..=56 => A::Repeated(Property::ALL[code as usize - 30]),
        60..=86 => A::DarkWithoutLight(Property::ALL[code as usize - 60]),
        101..=108 => A::Easing(easing_error(code - 100)),
        _ => unreachable!(),
    }
}
pub(super) fn transition_error(code: u64) -> T {
    match code {
        1 => T::TooMany,
        2 => T::NonFinite("duration"),
        3 => T::NonFinite("delay"),
        4 => T::NegativeDuration,
        5 => T::SpringDeclaresDuration,
        6 => T::SpringNegativeDelay,
        11..=18 => T::Easing(easing_error(code - 10)),
        21..=27 => T::Spring(
            [
                S::NonFinite("stiffness"),
                S::NonFinite("damping"),
                S::NonFinite("mass"),
                S::NonPositiveStiffness,
                S::NegativeDamping,
                S::NonPositiveMass,
                S::OutOfRange,
            ][code as usize - 21],
        ),
        _ => unreachable!(),
    }
}

fn easing(c: &[f64]) -> Easing {
    match c[0] as u32 {
        0 => Easing::Linear,
        1 => Easing::Ease,
        2 => Easing::EaseIn,
        3 => Easing::EaseOut,
        4 => Easing::EaseInOut,
        5 => Easing::CubicBezier {
            x1: c[3],
            y1: c[4],
            x2: c[5],
            y2: c[6],
        },
        6 => Easing::Steps {
            count: c[1] as u16,
            position: StepPosition::ALL[c[2] as usize],
        },
        7 => Easing::PiecewiseLinear(
            c[8..]
                .chunks_exact(2)
                .take(c[7] as usize)
                .map(|a| LinearStop {
                    input: a[0],
                    output: a[1],
                })
                .collect(),
        ),
        _ => unreachable!(),
    }
}
fn timing(c: &[f64]) -> TimingFunction {
    if c[0] == 8. {
        TimingFunction::Spring(SpringConfig {
            stiffness: c[3],
            damping: c[4],
            mass: c[5],
        })
    } else {
        TimingFunction::Easing(easing(c))
    }
}

// Project each numeric lane once, including the payload of a NaN.
fn raw(x: f64) -> f64 {
    (x as f32).to_bits() as f64
}
fn pack_curve(curves: &mut Vec<f64>, e: &Easing) {
    let mut fields = [0.; 8];
    match e {
        Easing::Linear => (),
        Easing::Ease => fields[0] = 1.,
        Easing::EaseIn => fields[0] = 2.,
        Easing::EaseOut => fields[0] = 3.,
        Easing::EaseInOut => fields[0] = 4.,
        Easing::CubicBezier { x1, y1, x2, y2 } => {
            fields = [5., 0., 0., raw(*x1), raw(*y1), raw(*x2), raw(*y2), 0.]
        }
        Easing::Steps { count, position } => {
            fields = [
                6.,
                *count as f64,
                *position as u8 as f64,
                0.,
                0.,
                0.,
                0.,
                0.,
            ]
        }
        Easing::PiecewiseLinear(stops) => {
            fields[0] = 7.;
            fields[7] = stops.len() as f64;
            curves.extend(fields);
            for s in stops {
                curves.extend([raw(s.input), raw(s.output)])
            }
            return;
        }
    }
    curves.extend(fields)
}
fn pack_timing(curves: &mut Vec<f64>, t: &TimingFunction) {
    match t {
        TimingFunction::Easing(e) => pack_curve(curves, e),
        TimingFunction::Spring(s) => curves.extend([
            8.,
            0.,
            0.,
            raw(s.stiffness),
            raw(s.damping),
            raw(s.mass),
            0.,
            0.,
        ]),
    }
}

fn value(v: &[f64]) -> (Property, Value) {
    (
        Property::ALL[v[0] as usize],
        Value::four(v[1], v[2], v[3], v[4]),
    )
}
impl Reader<'_> {
    pub(crate) fn timing_function(&mut self) -> Result<TimingFunction, DecodeError> {
        let (_, mut rows) = self.k_sequence(2)?;
        let c = &mut rows[12..];
        for i in (3..7).chain(8..c.len()) {
            c[i] = f32::from_bits(c[i] as u32) as f64;
        }
        Ok(timing(&rows[12..]))
    }
    /// Decode the K transition table.
    pub fn transitions(&mut self) -> Result<Transitions, DecodeError> {
        let (_, rows) = self.k_sequence(0)?;
        let mut row = &rows[1..];
        Ok(Transitions(
            (0..rows[0] as usize)
                .map(|_| {
                    let property = match row[0] as usize {
                        29 => TransitionProperty::All,
                        30 => TransitionProperty::BorderColor,
                        28 => TransitionProperty::Property(Property::D),
                        p => TransitionProperty::Property(Property::ALL[p]),
                    };
                    let t = Transition {
                        property,
                        duration: row[2],
                        delay: row[3],
                        timing: timing(&row[11..]),
                    };
                    row = &row[11 + row[10] as usize..];
                    t
                })
                .collect(),
        ))
    }
    /// Project the validated K lists to the public types.
    pub fn animations(&mut self) -> Result<Animations, DecodeError> {
        let (names, rows) = self.k_sequence(1)?;
        let mut row = &rows[1..];
        Ok(Animations(
            (0..rows[0] as usize)
                .map(|_| {
                    let (frames, rest) = row[11..].split_at(5 * row[8] as usize);
                    let (values, rest) = rest.split_at(row[9] as usize);
                    let (curves, next) = rest.split_at(row[10] as usize);
                    let list = frames
                        .chunks_exact(5)
                        .map(|f| {
                            let mut data = values[f[2] as usize..].chunks_exact(6).map(value);
                            Keyframe {
                                offset: f[0],
                                easing: (f[1] != 0.).then(|| easing(&curves[f[1] as usize..])),
                                values: data.by_ref().take(f[3] as usize).collect(),
                                dark: data.take(f[4] as usize).collect(),
                            }
                        })
                        .collect::<Vec<_>>();
                    let a = Animation {
                        name: std::str::from_utf8(&names[row[0] as usize..][..row[1] as usize])
                            .unwrap()
                            .to_owned(),
                        duration: row[2],
                        delay: row[3],
                        iterations: row[4],
                        direction: Direction::from_wire(row[5] as u8).unwrap(),
                        fill: FillMode::from_wire(row[6] as u8).unwrap(),
                        paused: row[7] != 0.,
                        keyframes: Keyframes(list.into()),
                        easing: easing(curves),
                    };
                    row = next;
                    a
                })
                .collect(),
        ))
    }
}

impl Writer {
    fn append_motion(&mut self, mode: u32, rows: &[f64], names: &[u8]) {
        let mut bytes = vec![0; 128];
        loop {
            let n =
                laser_style::ks_wire_write_motion(mode, rows, names, &mut bytes).unwrap() as usize;
            assert_ne!(n, 0);
            if n <= bytes.len() {
                return self.bytes(&bytes[..n]);
            }
            bytes.resize(n, 0)
        }
    }
    pub(crate) fn timing_function(&mut self, t: &TimingFunction) {
        let mut rows = vec![1.];
        rows.resize(12, 0.);
        pack_timing(&mut rows, t);
        rows[11] = (rows.len() - 12) as f64;
        self.append_motion(2, &rows, &[])
    }
    /// Borrow transition payloads for one K write.
    pub fn transitions(&mut self, t: &Transitions) {
        let mut rows = vec![t.0.len() as f64];
        for e in &t.0 {
            let p = match e.property {
                TransitionProperty::All => 29,
                TransitionProperty::BorderColor => 30,
                TransitionProperty::Property(p) => p as u8,
            };
            rows.extend([
                p as f64,
                0.,
                raw(e.duration),
                raw(e.delay),
                0.,
                0.,
                0.,
                0.,
                0.,
                0.,
                0.,
            ]);
            let at = rows.len();
            pack_timing(&mut rows, &e.timing);
            rows[at - 1] = (rows.len() - at) as f64;
        }
        self.append_motion(256, &rows, &[])
    }
    /// Borrow the motion model, keeping light and dark lists separate.
    pub fn animations(&mut self, a: &Animations) {
        let mut names = Vec::new();
        let mut rows = vec![a.0.len() as f64];
        for e in &a.0 {
            let mut curves = Vec::new();
            let mut values = Vec::new();
            pack_curve(&mut curves, &e.easing);
            rows.extend([
                names.len() as f64,
                e.name.len() as f64,
                raw(e.duration),
                raw(e.delay),
                raw(e.iterations),
                e.direction as u8 as f64,
                e.fill as u8 as f64,
                e.paused as u8 as f64,
                e.keyframes.0.len() as f64,
                0.,
                0.,
            ]);
            names.extend_from_slice(e.name.as_bytes());
            let at = rows.len();
            for f in e.keyframes.0.iter() {
                let curve = f.easing.as_ref().map_or(0, |e| {
                    let i = curves.len();
                    pack_curve(&mut curves, e);
                    i
                });
                rows.extend([
                    raw(f.offset),
                    curve as f64,
                    values.len() as f64,
                    f.values.len() as f64,
                    f.dark.len() as f64,
                ]);
                for (p, v) in f.values.iter().chain(&f.dark) {
                    values.extend([*p as u8 as f64, raw(v.x), raw(v.y), raw(v.z), raw(v.w), 0.]);
                }
            }
            rows[at - 2] = values.len() as f64;
            rows[at - 1] = curves.len() as f64;
            rows.extend(values);
            rows.extend(curves);
        }
        self.append_motion(257, &rows, &names)
    }
}
