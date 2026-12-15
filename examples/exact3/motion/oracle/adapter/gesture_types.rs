//! Gesture declarations, borrowed text and scalar wire conversions.
use laser_motion as k;
// DECLARATIONS
// ROWS
impl std::error::Error for GestureError {}
impl From<crate::EngineError> for GestureError {
    fn from(value: crate::EngineError) -> Self {
        match k::motion_gesture_error_from().unwrap() {
            9 => Self::EngineRefused(value),
            _ => unreachable!(),
        }
    }
}
impl fmt::Display for GestureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let debug;
        let (tag, node, detail) = match self {
            Self::InvalidSample(why) => (0, 0, *why),
            Self::InvalidSpec(why) => (1, 0, *why),
            Self::ContactLimitExceeded => (2, 0, ""),
            Self::RecognizerLimitExceeded => (3, 0, ""),
            Self::UnknownGesture => (4, 0, ""),
            Self::ConflictingRelation(why) => (5, 0, *why),
            Self::CyclicRelation => (6, 0, ""),
            Self::DepthExceeded => (7, 0, ""),
            Self::UnobservedSlot { node, property } => (8, *node, property.name()),
            Self::EngineRefused(e) => {
                debug = format!("{e:?}");
                (9, 0, debug.as_str())
            }
        };
        let mut dst = vec![0; detail.len() + 192];
        let n = k::motion_gesture_error_fmt(tag, node, detail.as_bytes(), &mut dst).unwrap();
        assert_eq!(n.status, 0);
        f.write_str(std::str::from_utf8(&dst[..n.end as usize]).unwrap())
    }
}
impl From<k::MotionEdgeDistances> for EdgeDistances {
    fn from(v: k::MotionEdgeDistances) -> Self {
        Self {
            leading: v.leading,
            trailing: v.trailing,
        }
    }
}
impl Default for EdgeDistances {
    fn default() -> Self {
        k::motion_edge_distances_default().unwrap().into()
    }
}
impl Default for EdgeYield {
    fn default() -> Self {
        Self::Leading {
            inset: k::motion_edge_yield_default().unwrap(),
        }
    }
}
impl PointerSample {
    /// Create a sample with unrestricted edges.
    pub fn new(pointer_id: u32, phase: PointerPhase, x: f64, y: f64, time_s: f64) -> Self {
        let s = k::motion_pointer_sample_new(pointer_id, phase as u32, x, y, time_s).unwrap();
        let phase = [
            PointerPhase::Down,
            PointerPhase::Move,
            PointerPhase::Up,
            PointerPhase::Cancel,
            PointerPhase::LostCapture,
        ][s.phase as usize];
        Self {
            pointer_id: s.pointer_id,
            phase,
            x: s.x,
            y: s.y,
            time_s: s.time_s,
            edge: s.edge.into(),
        }
    }
}
impl PlatformFeel {
    fn unpack(v: k::MotionPlatformFeel) -> Self {
        Self {
            slop: v.slop,
            deceleration_tau_s: v.deceleration_tau_s,
            spring: crate::SpringConfig {
                stiffness: v.spring.stiffness,
                damping: v.spring.damping,
                mass: v.spring.mass,
            },
        }
    }
    /// iOS presets.
    pub fn ios() -> Self {
        Self::unpack(k::motion_platform_feel_ios().unwrap())
    }
    /// Android presets.
    pub fn android() -> Self {
        Self::unpack(k::motion_platform_feel_android().unwrap())
    }
    /// Web presets.
    pub fn web() -> Self {
        Self::unpack(k::motion_platform_feel_web().unwrap())
    }
}
impl TouchAction {
    // MASKS
    /// Select valid permission bits.
    pub fn from_bits(bits: u8) -> Self {
        Self(k::motion_touch_action_from_bits(bits).unwrap())
    }
    /// Underlying six-bit permission mask.
    pub fn bits(self) -> u8 {
        k::motion_touch_action_bits(self.0).unwrap()
    }
    /// Common permissions.
    pub fn intersect(self, other: Self) -> Self {
        Self(k::motion_touch_action_intersect(self.0, other.0).unwrap())
    }
    /// Canonical CSS text.
    pub fn as_css(self) -> String {
        let mut dst = [0; 40];
        let n = k::motion_touch_action_as_css(self.0, &mut dst).unwrap();
        assert_eq!(n.status, 0);
        std::str::from_utf8(&dst[..n.end as usize])
            .unwrap()
            .to_owned()
    }
}
impl GestureSpec {
    pub(crate) fn row(&self) -> [f64; 9] {
        spec_row(self)
    }
    pub(crate) fn unpack(r: &[f64]) -> Self {
        unpack_spec(r)
    }
    /// Single tap.
    pub fn tap() -> Self {
        let mut r = [0.; 9];
        assert!(k::motion_gesture_spec_tap(&mut r).unwrap());
        Self::unpack(&r)
    }
    /// Tap sequence.
    pub fn multi_tap(taps: u8) -> Self {
        let mut r = [0.; 9];
        assert!(k::motion_gesture_spec_multi_tap(taps, &mut r).unwrap());
        Self::unpack(&r)
    }
    /// Press and hold.
    pub fn long_press(duration: f64) -> Self {
        let mut r = [0.; 9];
        assert!(k::motion_gesture_spec_long_press(duration, &mut r).unwrap());
        Self::unpack(&r)
    }
    /// Pan on selected axes.
    pub fn pan(axes: PanAxes) -> Self {
        let mut r = [0.; 9];
        assert!(k::motion_gesture_spec_pan(axes as u32, &mut r).unwrap());
        Self::unpack(&r)
    }
    /// Two-finger scale.
    pub fn pinch() -> Self {
        let mut r = [0.; 9];
        assert!(k::motion_gesture_spec_pinch(&mut r).unwrap());
        Self::unpack(&r)
    }
    /// Two-finger rotation.
    pub fn rotate() -> Self {
        let mut r = [0.; 9];
        assert!(k::motion_gesture_spec_rotate(&mut r).unwrap());
        Self::unpack(&r)
    }
    /// Verify recognizer bounds.
    pub fn validate(&self) -> Result<(), GestureError> {
        // REASONS
        let status = k::motion_gesture_spec_validate(&self.row()).unwrap();
        if status == 0 {
            Ok(())
        } else {
            Err(GestureError::InvalidSpec(REASONS[status as usize - 1]))
        }
    }
}
