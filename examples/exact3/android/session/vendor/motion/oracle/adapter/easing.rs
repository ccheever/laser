//! Public Rust representation and conversions for the K curve library.
use laser_motion as k;

// DECLARATIONS

impl StepPosition {
    /// Positions in wire order.
    pub const ALL: [Self; 4] = [
        Self::JumpStart,
        Self::JumpEnd,
        Self::JumpNone,
        Self::JumpBoth,
    ];

    /// Decode one position.
    pub fn from_wire(value: u8) -> Option<Self> {
        let id = k::motion_step_position_from_wire(value.into()).unwrap();
        Self::ALL.get(id as usize).copied()
    }

    /// Borrow the static spelling selected by K.
    pub fn name(self) -> &'static str {
        let mut buf = [0u8; 10];
        let n = k::motion_step_position_name(self as u32, &mut buf).unwrap();
        match &buf[..n.end as usize] {
            b"jump-start" => "jump-start",
            b"jump-end" => "jump-end",
            b"jump-none" => "jump-none",
            b"jump-both" => "jump-both",
            _ => unreachable!(),
        }
    }
}

impl std::fmt::Display for EasingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut buf = [0u8; 96];
        let n = k::motion_easing_error_fmt(*self as u32 + 1, &mut buf).unwrap();
        assert_eq!(n.status, 0);
        f.write_str(std::str::from_utf8(&buf[..n.end as usize]).unwrap())
    }
}

impl Easing {
    pub(crate) fn packed(&self) -> (k::MotionCurve, Vec<f64>) {
        let mut c = k::MotionCurve::default();
        let mut data = Vec::new();
        c.kind = match *self {
            Self::Linear => 0,
            Self::Ease => 1,
            Self::EaseIn => 2,
            Self::EaseOut => 3,
            Self::EaseInOut => 4,
            Self::CubicBezier { x1, y1, x2, y2 } => {
                (c.x1, c.y1, c.x2, c.y2) = (x1, y1, x2, y2);
                5
            }
            Self::Steps { count, position } => {
                c.count = count.into();
                c.position = position as u32;
                6
            }
            Self::PiecewiseLinear(ref stops) => {
                data = stops.iter().flat_map(|s| [s.input, s.output]).collect();
                7
            }
        };
        (c, data)
    }

    /// Validate all parameters.
    pub fn validate(&self) -> Result<(), EasingError> {
        let (c, s) = self.packed();
        let code = k::motion_easing_validate(&c, &s).unwrap();
        if code == 0 {
            Ok(())
        } else {
            Err(decode_error(code))
        }
    }

    /// Whether validation encounters non-finite parameters.
    pub fn is_finite(&self) -> bool {
        let (c, s) = self.packed();
        k::motion_easing_is_finite(&c, &s).unwrap()
    }

    /// Serialize as CSS.
    pub fn css(&self) -> String {
        let (c, s) = self.packed();
        let n = k::motion_easing_css(&c, &s, &mut []).unwrap();
        let mut buf = vec![0; usize::try_from(n.needed).unwrap()];
        let written = k::motion_easing_css(&c, &s, &mut buf).unwrap();
        assert_eq!(written.status, 0);
        String::from_utf8(buf).unwrap()
    }

    fn unpack(n: k::MotionNumber) -> f64 {
        assert!(n.present, "x is below the last stop");
        n.value
    }

    /// Progress at the input fraction.
    pub fn progress(&self, input: f64) -> f64 {
        let (c, s) = self.packed();
        Self::unpack(k::motion_easing_progress(&c, &s, input).unwrap())
    }

    /// Progress on the requested side of a discontinuity.
    pub fn progress_from(&self, input: f64, before: bool) -> f64 {
        let (c, s) = self.packed();
        Self::unpack(k::motion_easing_progress_from(&c, &s, input, before).unwrap())
    }
}

pub(crate) fn decode_error(code: u32) -> EasingError {
    use EasingError::*;
    let errors = [
        NonFinite,
        ControlPointOutOfRange,
        ZeroSteps,
        JumpNoneNeedsTwoSteps,
        TooFewStops,
        StopsNotSorted,
        StopOutOfRange,
        TooManyStops,
    ];
    errors[code as usize - 1]
}
