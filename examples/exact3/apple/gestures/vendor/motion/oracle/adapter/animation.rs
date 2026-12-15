//! Conversion of stock keyframe records and references at the K boundary.
use crate::easing::{Easing, EasingError};
use crate::property::{Property, Value};
use laser_motion as k;

// DECLARATIONS

// ROWS

fn names(s: k::MotionSpan) -> &'static str {
    &NAMES[s.first as usize..(s.first + s.count) as usize]
}
impl Direction {
    /// CSS spelling.
    pub fn name(self) -> &'static str {
        names(k::motion_direction_name(self as u32).unwrap())
    }
    /// Decode the wire ordinal.
    pub fn from_wire(v: u8) -> Option<Self> {
        [
            Self::Normal,
            Self::Reverse,
            Self::Alternate,
            Self::AlternateReverse,
        ]
        .get(k::motion_direction_from_wire(v).unwrap() as usize)
        .copied()
    }
}
impl FillMode {
    /// CSS spelling.
    pub fn name(self) -> &'static str {
        names(k::motion_fill_mode_name(self as u32).unwrap())
    }
    /// Decode the wire ordinal.
    pub fn from_wire(v: u8) -> Option<Self> {
        [Self::None, Self::Forwards, Self::Backwards, Self::Both]
            .get(k::motion_fill_mode_from_wire(v).unwrap() as usize)
            .copied()
    }
}
fn checked(code: u32) -> Result<(), AnimationError> {
    use AnimationError::*;
    Err(match code {
        0 => return Ok(()),
        1 => TooMany,
        2 => TooManyKeyframes,
        3 => TooManyValues,
        6 => NegativeDuration,
        7 => NegativeCount,
        8 => OffsetOutOfRange,
        9 => Unordered,
        10 => ValueShape,
        12 => HalfShadow,
        14 => AxesDiffer,
        15 => Endless,
        20..=24 => NonFinite(
            [
                "duration",
                "delay",
                "iteration count",
                "keyframe offset",
                "keyframe value",
            ][(code - 20) as usize],
        ),
        30..=58 => Repeated(Property::from_slot(code - 30)),
        60..=88 => DarkWithoutLight(Property::from_slot(code - 60)),
        101..=108 => Easing(crate::easing::decode_error(code - 100)),
        _ => unreachable!(),
    })
}
impl std::fmt::Display for AnimationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use AnimationError::*;
        let mut field = "";
        let code = match *self {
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
            NonFinite("iteration count") => 22,
            NonFinite(s) => {
                field = s;
                25
            }
            Repeated(p) => 30 + p as u32,
            DarkWithoutLight(p) => 60 + p as u32,
            Easing(e) => 101 + e as u32,
        };
        let mut buf = vec![0; field.len() + 256];
        let w = k::motion_animation_error_fmt(code, field.as_bytes(), &mut buf).unwrap();
        assert_eq!(w.status, 0);
        f.write_str(std::str::from_utf8(&buf[..w.end as usize]).unwrap())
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
fn optional(v: k::MotionNumber) -> Option<f64> {
    v.present.then_some(v.value)
}
fn properties(mask: u32) -> Vec<Property> {
    let mut slots = [0; 29];
    let n = k::motion_anim_publish_properties(mask, &mut slots).unwrap();
    slots[..n as usize]
        .iter()
        .copied()
        .map(Property::from_slot)
        .collect()
}
impl Rows {
    fn mask(&self) -> u32 {
        k::motion_keyframes_properties(&self.frames, &self.values).unwrap()
    }
    fn track(&self, p: Property, under: Value, dark: bool) -> Vec<f64> {
        let mut dst = vec![0.; 8 * (self.frames.len() / 5 + 2)];
        let n = k::motion_keyframes_track(
            &self.frames,
            &self.values,
            &self.curves,
            p as u32,
            &under.to_k(),
            dark,
            &mut dst,
        )
        .unwrap();
        assert_ne!(n, u32::MAX);
        dst.truncate(8 * n as usize);
        dst
    }
}
impl Keyframe {
    /// Axis tags in ascending order.
    pub fn axis_tags(&self) -> Vec<u32> {
        let mut r = Rows::default();
        r.entries(&self.values);
        let mut tags = vec![0; self.values.len()];
        let n = k::motion_animation_keyframe_axis_tags(&r.values, &mut tags).unwrap();
        assert_ne!(n, u32::MAX);
        tags.truncate(n as usize);
        tags
    }
}
impl Keyframes {
    fn mask(&self) -> u32 {
        Rows::new(self, &Easing::Ease).mask()
    }
    /// Properties in wire order.
    pub fn properties(&self) -> Vec<Property> {
        properties(self.mask())
    }
    /// Check the whole keyframe sequence.
    pub fn validate(&self) -> Result<(), AnimationError> {
        let r = Rows::new(self, &Easing::Ease);
        checked(k::motion_keyframes_validate(&r.frames, &r.values, &r.curves).unwrap())
    }
    /// Reattach the easing references selected by K.
    pub fn track<'a>(
        &'a self,
        p: Property,
        under: Value,
        dark: bool,
        easing: &'a Easing,
    ) -> Vec<(f64, &'a Easing, Value)> {
        let rows = Rows::new(self, easing);
        let data = rows.track(p, under, dark);
        data.chunks_exact(8)
            .map(|row| {
                let source = row[1] as usize;
                let e = if source == 0 {
                    easing
                } else {
                    self.0[source - 1].easing.as_ref().unwrap_or(easing)
                };
                (row[0], e, unpack(&row[3..]))
            })
            .collect()
    }
}
impl Default for Animation {
    fn default() -> Self {
        let a = k::motion_animation_default().unwrap();
        assert_eq!((a.name.count, a.easing, a.keyframes.item0.count), (0, 1, 0));
        Self {
            name: String::new(),
            duration: a.duration,
            delay: a.delay,
            easing: Easing::Ease,
            iterations: a.iterations,
            direction: Direction::from_wire(a.direction as u8).unwrap(),
            fill: FillMode::from_wire(a.fill as u8).unwrap(),
            paused: a.paused,
            keyframes: Keyframes::default(),
        }
    }
}
impl Animation {
    fn header(&self) -> k::MotionAnimation {
        k::MotionAnimation {
            name: k::MotionSpan {
                first: 0,
                count: self.name.len().try_into().unwrap(),
            },
            duration: self.duration,
            delay: self.delay,
            easing: 0,
            iterations: self.iterations,
            direction: self.direction as u32,
            fill: self.fill as u32,
            paused: self.paused,
            keyframes: k::MotionKeyframes {
                item0: k::MotionSpan {
                    first: 0,
                    count: self.keyframes.0.len().try_into().unwrap(),
                },
            },
        }
    }
    fn rows(&self) -> Rows {
        Rows::new(&self.keyframes, &self.easing)
    }
    fn status(&self) -> u32 {
        let r = self.rows();
        k::motion_animation_validate(&self.header(), &r.frames, &r.values, &r.curves).unwrap()
    }
    /// Check timing and keyframes.
    pub fn validate(&self) -> Result<(), AnimationError> {
        checked(self.status())
    }
    /// All required fields are finite.
    pub fn is_finite(&self) -> bool {
        k::motion_animation_is_finite(self.status()).unwrap()
    }
    /// Time across iterations.
    pub fn active_duration(&self) -> f64 {
        k::motion_animation_active_duration(&self.header()).unwrap()
    }
    /// End time including delay.
    pub fn end_time(&self) -> f64 {
        k::motion_animation_end_time(&self.header()).unwrap()
    }
    /// Current timing phase.
    pub fn phase(&self, t: f64) -> Phase {
        [Phase::Before, Phase::Active, Phase::After]
            [k::motion_animation_phase(&self.header(), t).unwrap() as usize]
    }
    /// Progress with direction and fill applied.
    pub fn directed_progress(&self, t: f64) -> Option<f64> {
        optional(k::motion_animation_directed_progress(&self.header(), t).unwrap())
    }
    pub(crate) fn sample_time(&self, t: f64) -> (Phase, f64) {
        (
            self.phase(t),
            k::motion_animation_sample_time(&self.header(), t).unwrap(),
        )
    }
    /// Sample in light mode.
    pub fn sample(&self, t: f64, p: Property, under: Value) -> Option<Value> {
        let r = self.rows();
        let track = r.track(p, under, false);
        let mut buf = [0.; 5];
        let flag = k::motion_animation_sample(
            &self.header(),
            t,
            p as u32,
            r.mask(),
            &track,
            &r.curves,
            &mut buf,
        )
        .unwrap();
        assert!(flag <= 1);
        (flag == 1).then(|| unpack(&buf))
    }
    /// Sample using the selected appearance.
    pub fn sample_in(&self, t: f64, p: Property, under: Value, dark: bool) -> Option<Value> {
        let r = self.rows();
        let track = r.track(p, under, dark);
        let mut buf = [0.; 5];
        let flag = k::motion_animation_sample_in(
            &self.header(),
            t,
            p as u32,
            r.mask(),
            &track,
            &r.curves,
            &mut buf,
        )
        .unwrap();
        assert!(flag <= 1);
        (flag == 1).then(|| unpack(&buf))
    }
    /// Interpolate the property at the requested progress.
    pub fn value_at(&self, progress: f64, p: Property, under: Value, dark: bool) -> Value {
        let r = self.rows();
        let track = r.track(p, under, dark);
        k::motion_animation_value_at(&track, &r.curves, progress)
            .unwrap()
            .into()
    }
}
impl Animations {
    /// Empty list.
    pub const NONE: Self = Self(Vec::new());
    fn codes(&self) -> Vec<u32> {
        self.0.iter().map(Animation::status).collect()
    }
    fn ends(&self) -> Vec<f64> {
        self.0.iter().map(Animation::end_time).collect()
    }
    /// Validate all animations.
    pub fn validate(&self) -> Result<(), AnimationError> {
        checked(k::motion_animations_validate(&self.codes()).unwrap())
    }
    /// Check required numbers.
    pub fn is_finite(&self) -> bool {
        k::motion_animations_is_finite(&self.codes()).unwrap()
    }
    /// Latest end time.
    pub fn end_time(&self) -> f64 {
        k::motion_animations_end_time(&self.ends()).unwrap()
    }
    /// Check finite exit behavior.
    pub fn validate_ending(&self) -> Result<(), AnimationError> {
        let paused: Vec<_> = self.0.iter().map(|a| a.paused as u8).collect();
        checked(k::motion_animations_validate_ending(&self.codes(), &self.ends(), &paused).unwrap())
    }
    /// Union of affected properties.
    pub fn properties(&self) -> Vec<Property> {
        let masks: Vec<_> = self.0.iter().map(|a| a.keyframes.mask()).collect();
        properties(k::motion_animations_properties(&masks).unwrap())
    }
}
