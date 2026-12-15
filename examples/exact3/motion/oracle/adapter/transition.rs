//! Bridge declaration and running state representations. Clocks,
//! shortening, sampling, matching and all error selection run in K.
use crate::easing::{Easing, EasingError};
use crate::property::{Property, Value};
use crate::spring::{SpringConfig, SpringError};
use laser_motion as k;

// DECLARATIONS

impl TransitionProperty {
    fn encode(self) -> u32 {
        match self {
            Self::All => 29,
            Self::Property(p) => p as u32,
            Self::BorderColor => 30,
        }
    }
    pub(crate) fn decode(code: u32) -> Self {
        match code {
            29 => Self::All,
            30 => Self::BorderColor,
            p => Self::Property(Property::from_slot(p)),
        }
    }
    /// Check coverage.
    pub fn covers(self, p: Property) -> bool {
        k::motion_transition_property_covers(self.encode(), p as u32).unwrap()
    }
    /// Look up the author spelling.
    pub fn from_name(s: &str) -> Option<Self> {
        let code = k::motion_transition_property_from_name(s.as_bytes()).unwrap();
        (code != u32::MAX).then(|| Self::decode(code))
    }
    /// Return the CSS spelling.
    pub fn css_name(self) -> &'static str {
        let s = k::motion_transition_property_css_name(self.encode()).unwrap();
        &NAMES[s.first as usize..(s.first + s.count) as usize]
    }
}

pub(crate) fn decode_error(code: u32) -> Result<(), TransitionError> {
    use TransitionError::*;
    Err(match code {
        0 => return Ok(()),
        1 => TooMany,
        2 => NonFinite("duration"),
        3 => NonFinite("delay"),
        4 => NegativeDuration,
        5 => SpringDeclaresDuration,
        6 => SpringNegativeDelay,
        11..=18 => Easing(crate::easing::decode_error(code - 10)),
        21..=27 => Spring(crate::spring::decode_error(code - 20)),
        _ => unreachable!(),
    })
}
impl std::fmt::Display for TransitionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use TransitionError::*;
        let (code, field) = match self {
            TooMany => (1, ""),
            NonFinite(name) => (7, *name),
            NegativeDuration => (4, ""),
            SpringDeclaresDuration => (5, ""),
            SpringNegativeDelay => (6, ""),
            Easing(e) => (11 + *e as u32, ""),
            Spring(e) => (20 + crate::spring::encode_error(e), ""),
        };
        let mut buf = vec![0; field.len() + 256];
        let n = k::motion_transition_error_fmt(code, field.as_bytes(), &mut buf).unwrap();
        assert_eq!(n.status, 0);
        f.write_str(std::str::from_utf8(&buf[..n.end as usize]).unwrap())
    }
}

type Parts = (
    k::MotionTransition,
    k::MotionCurve,
    Vec<f64>,
    k::MotionSpringConfig,
);
impl Transition {
    /// Default declaration.
    pub const INITIAL: Self = Self {
        property: TransitionProperty::All,
        duration: 0.,
        delay: 0.,
        timing: TimingFunction::Easing(Easing::Ease),
    };
    pub(crate) fn parts(&self) -> Parts {
        let (kind, c, stops, spring) = match &self.timing {
            TimingFunction::Easing(e) => {
                let (c, s) = e.packed();
                (c.kind, c, s, k::MotionSpringConfig::default())
            }
            TimingFunction::Spring(s) => (8, k::MotionCurve::default(), vec![], s.to_k()),
        };
        (
            k::MotionTransition {
                property: self.property.encode(),
                duration: self.duration,
                delay: self.delay,
                timing: kind,
            },
            c,
            stops,
            spring,
        )
    }
    fn from_k(d: k::MotionTransition, timing: TimingFunction) -> Self {
        Self {
            property: TransitionProperty::decode(d.property),
            duration: d.duration,
            delay: d.delay,
            timing,
        }
    }
    /// Construct a declaration without delay.
    pub fn new(property: TransitionProperty, duration: f64, timing: TimingFunction) -> Self {
        let kind = match &timing {
            TimingFunction::Easing(e) => e.packed().0.kind,
            TimingFunction::Spring(_) => 8,
        };
        Self::from_k(
            k::motion_transition_new(property.encode(), duration, kind).unwrap(),
            timing,
        )
    }
    fn status(&self) -> u32 {
        let (d, c, stops, spring) = self.parts();
        k::motion_transition_validate(&d, &c, &stops, &spring).unwrap()
    }
    /// Check the timing constraints.
    pub fn validate(&self) -> Result<(), TransitionError> {
        decode_error(self.status())
    }
    /// All parameters finite.
    pub fn is_finite(&self) -> bool {
        let (d, c, stops, spring) = self.parts();
        k::motion_transition_is_finite(&d, &c, &stops, &spring).unwrap()
    }
    /// Effective timing for a property.
    pub fn governing(&self, p: Property) -> Self {
        let (d, _, _, spring) = self.parts();
        let mut buf = [0.; 4803];
        let count = k::motion_transition_governing(&d, p as u32, &spring, &mut buf).unwrap();
        if count == 0 {
            return self.clone();
        }
        let n = usize::try_from(count).unwrap();
        let stops = buf[1..1 + 2 * n]
            .chunks_exact(2)
            .map(|p| crate::LinearStop {
                input: p[0],
                output: p[1],
            })
            .collect();
        Self {
            duration: buf[0],
            timing: TimingFunction::Easing(Easing::PiecewiseLinear(stops)),
            ..self.clone()
        }
    }
    /// Whether a change starts a transition.
    pub fn starts(&self) -> bool {
        k::motion_transition_starts(&self.parts().0).unwrap()
    }
}

impl Transitions {
    /// No declarations.
    pub const NONE: Self = Self(Vec::new());
    /// The initial list.
    pub fn initial() -> Self {
        let d = k::motion_transitions_initial().unwrap();
        assert_eq!(d.timing, 1);
        Self(vec![Transition::from_k(
            d,
            TimingFunction::Easing(Easing::Ease),
        )])
    }
    /// Find the governing declaration.
    pub fn matching(&self, p: Property) -> Option<&Transition> {
        let selectors: Vec<_> = self.0.iter().map(|d| d.property.encode()).collect();
        self.0
            .get(k::motion_transitions_matching(&selectors, p as u32).unwrap() as usize)
    }
    /// Validate the whole list.
    pub fn validate(&self) -> Result<(), TransitionError> {
        let codes: Vec<_> = self.0.iter().map(Transition::status).collect();
        decode_error(k::motion_transitions_validate(&codes).unwrap())
    }
    /// Whether every entry is finite.
    pub fn is_finite(&self) -> bool {
        let flags: Vec<_> = self.0.iter().map(|d| d.is_finite() as u8).collect();
        k::motion_transitions_is_finite(&flags).unwrap()
    }
}

fn unpack(row: &[f64]) -> Value {
    Value {
        x: row[0],
        y: row[1],
        z: row[2],
        w: row[3],
        oklab: row[4] != 0.,
    }
}
struct RunParts {
    r: k::MotionRunning,
    c: k::MotionCurve,
    stops: Vec<f64>,
    spring: k::MotionSpringConfig,
    velocity: k::MotionValue,
    duration: f64,
    pending: f64,
}
impl Running {
    fn parts(&self) -> RunParts {
        let (curve, c, stops, spring, velocity, duration) = match &self.curve {
            Curve::Spring {
                config,
                velocity,
                settle,
            } => (
                8,
                k::MotionCurve::default(),
                Vec::new(),
                config.to_k(),
                velocity.to_k(),
                *settle,
            ),
            Curve::Easing { easing, duration } => {
                let (c, s) = easing.packed();
                (
                    c.kind,
                    c,
                    s,
                    k::MotionSpringConfig::default(),
                    k::MotionValue::default(),
                    *duration,
                )
            }
        };
        let r = k::MotionRunning {
            origin: self.from.to_k(),
            to: self.to.to_k(),
            start: self.start,
            curve,
            reversing_adjusted_start: self.reversing_adjusted_start.to_k(),
            reversing_shortening: self.reversing_shortening,
            pending: self.pending.map_or(u32::MAX, |_| 0),
        };
        RunParts {
            r,
            c,
            stops,
            spring,
            velocity,
            duration,
            pending: self.pending.unwrap_or(0.),
        }
    }

    pub fn start(
        declaration: &Transition,
        from: Value,
        to: Value,
        velocity: Value,
        now: f64,
        reversing_adjusted_start: Value,
        reversing_shortening: f64,
    ) -> Running {
        let (d, _, _, spring) = declaration.parts();
        let mut info = [0.; 6];
        let r = k::motion_running_start(
            &d,
            &spring,
            &from.to_k(),
            &to.to_k(),
            &velocity.to_k(),
            now,
            &reversing_adjusted_start.to_k(),
            reversing_shortening,
            &mut info,
        )
        .unwrap();
        assert_eq!(r.curve, d.timing);
        let curve = match &declaration.timing {
            TimingFunction::Easing(easing) => Curve::Easing {
                easing: easing.clone(),
                duration: info[0],
            },
            TimingFunction::Spring(c) => Curve::Spring {
                config: *c,
                velocity: unpack(&info[1..]),
                settle: info[0],
            },
        };
        assert_eq!(r.pending, u32::MAX);
        Running {
            from: r.origin.into(),
            to: r.to.into(),
            start: r.start,
            curve,
            reversing_adjusted_start: r.reversing_adjusted_start.into(),
            reversing_shortening: r.reversing_shortening,
            pending: None,
        }
    }
    pub fn easing_progress(&self, now: f64) -> f64 {
        let p = self.parts();
        k::motion_running_easing_progress(&p.r, &p.c, &p.stops, p.duration, p.pending, now).unwrap()
    }
    pub fn sample(&self, now: f64) -> RunningSample {
        let p = self.parts();
        let s = k::motion_running_sample(
            &p.r,
            &p.c,
            &p.stops,
            &p.spring,
            &p.velocity,
            p.duration,
            p.pending,
            now,
        )
        .unwrap();
        RunningSample {
            value: s.value.into(),
            velocity: s.velocity.into(),
            done: s.done,
        }
    }
    pub fn spring_frames(&self) -> Option<(f64, Vec<Value>)> {
        let p = self.parts();
        let run = |buf: &mut [f64]| {
            k::motion_running_spring_frames(&p.r, &p.spring, &p.velocity, p.duration, buf).unwrap()
        };
        let size = run(&mut []);
        if size == 0 {
            return None;
        }
        let n = usize::try_from(-size).unwrap();
        let mut buf = vec![0.; 5 * n + 1];
        assert_eq!(run(&mut buf), -size);
        Some((buf[0], buf[1..].chunks_exact(5).map(unpack).collect()))
    }
    pub fn end_at(&self, now: f64) -> f64 {
        let p = self.parts();
        k::motion_running_end_at(&p.r, p.duration, p.pending, now).unwrap()
    }
    pub fn start_at(&self, now: f64) -> f64 {
        let p = self.parts();
        k::motion_running_start_at(&p.r, p.pending, now).unwrap()
    }
    pub fn end_time(&self) -> f64 {
        let p = self.parts();
        k::motion_running_end_time(&p.r, p.duration).unwrap()
    }
}
